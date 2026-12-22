use crate::logging::LogStore;
use crate::profiles::OfflineGeoIp;
use anyhow::{anyhow, Result};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::watch;

// ============================================================================
// TLS ClientHello Parser & Shaper (exact port of HelloParser / HelloShaper / ShapeBook)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedHello {
    pub total_length: usize,
    pub record_payload_length: usize,
    pub handshake_length: usize,
    pub extensions_length_offset: Option<usize>,
    pub extensions_end_offset: usize,
    pub sni_start: Option<usize>,
    pub sni_length: usize,
    pub sni_host: Option<String>,
    pub has_padding_extension: bool,
}

pub fn parse_client_hello(data: &[u8]) -> Option<ParsedHello> {
    if data.len() < 5 + 4 + 38 {
        return None;
    }
    if data[0] != 0x16 {
        return None;
    }
    let ver_major = data[1];
    let ver_minor = data[2];
    if ver_major != 0x03 || ver_minor > 0x04 {
        return None;
    }
    let record_len = u16::from_be_bytes([data[3], data[4]]) as usize;
    if record_len < 4 + 38 {
        return None;
    }
    let total_len = 5 + record_len;
    if total_len > data.len() {
        return None;
    }
    if data[5] != 0x01 {
        return None;
    }
    let handshake_len = ((data[6] as usize) << 16) | ((data[7] as usize) << 8) | (data[8] as usize);
    if handshake_len < 38 || 4 + handshake_len > record_len {
        return None;
    }
    let body_end = 9 + handshake_len;
    let mut pos = 9 + 34; // version(2) + random(32)
    if pos + 1 > body_end {
        return None;
    }
    let sid_len = data[pos] as usize;
    pos += 1 + sid_len;
    if pos + 2 > body_end {
        return None;
    }
    let cs_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
    if cs_len % 2 != 0 || pos + 2 + cs_len > body_end {
        return None;
    }
    pos += 2 + cs_len;
    if pos + 1 > body_end {
        return None;
    }
    let comp_len = data[pos] as usize;
    pos += 1 + comp_len;
    if pos > body_end {
        return None;
    }
    if pos == body_end {
        return Some(ParsedHello {
            total_length: total_len,
            record_payload_length: record_len,
            handshake_length: handshake_len,
            extensions_length_offset: None,
            extensions_end_offset: body_end,
            sni_start: None,
            sni_length: 0,
            sni_host: None,
            has_padding_extension: false,
        });
    }
    if pos + 2 > body_end {
        return None;
    }
    let ext_len_off = pos;
    let ext_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
    pos += 2;
    let ext_end = pos + ext_len;
    if ext_end > body_end {
        return None;
    }
    let mut sni_start = None;
    let mut sni_length = 0usize;
    let mut sni_host = None;
    let mut has_padding = false;
    let mut ep = pos;
    while ep < ext_end {
        if ep + 4 > ext_end {
            return None;
        }
        let ext_type = u16::from_be_bytes([data[ep], data[ep + 1]]);
        let elen = u16::from_be_bytes([data[ep + 2], data[ep + 3]]) as usize;
        let ed_start = ep + 4;
        let ed_end = ed_start + elen;
        if ed_end > ext_end {
            return None;
        }
        if ext_type == 0x0000 && sni_start.is_none() {
            if elen < 2 {
                return None;
            }
            let list_len = u16::from_be_bytes([data[ed_start], data[ed_start + 1]]) as usize;
            let mut ip = ed_start + 2;
            let list_end = ip + list_len;
            if list_end > ed_end {
                return None;
            }
            while ip < list_end {
                if ip + 3 > list_end {
                    return None;
                }
                let nt = data[ip];
                let nl = u16::from_be_bytes([data[ip + 1], data[ip + 2]]) as usize;
                let ns = ip + 3;
                let ne = ns + nl;
                if ne > list_end {
                    return None;
                }
                if nt == 0 && nl > 0 && sni_start.is_none() {
                    sni_start = Some(ns);
                    sni_length = nl;
                    sni_host = Some(String::from_utf8_lossy(&data[ns..ne]).into_owned());
                }
                ip = ne;
            }
        } else if ext_type == 0x0015 {
            has_padding = true;
        }
        ep = ed_end;
    }
    Some(ParsedHello {
        total_length: total_len,
        record_payload_length: record_len,
        handshake_length: handshake_len,
        extensions_length_offset: Some(ext_len_off),
        extensions_end_offset: ext_end,
        sni_start,
        sni_length,
        sni_host,
        has_padding_extension: has_padding,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SplitMode {
    None,
    SniMid,
    SniBracket,
    FirstBytePlusSni,
    SmallChunks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeRecipe {
    pub id: String,
    pub label_fa: String,
    pub split_mode: SplitMode,
    pub chunk_min_bytes: usize,
    pub chunk_max_bytes: usize,
    pub max_chunks: usize,
    pub record_fragments: usize,
    pub delay_min_ms: u64,
    pub delay_max_ms: u64,
    pub first_record_version: Option<u16>,
    pub padding_bytes: usize,
    pub xray_frag_packets: Option<String>,
    pub xray_frag_lengths: Option<String>,
    pub xray_frag_delays: Option<String>,
    pub xray_max_split: usize,
}

pub fn shape_book() -> Vec<ShapeRecipe> {
    vec![
        ShapeRecipe {
            id: "s01".into(), label_fa: "تکه‌تکه کوچک TLS".into(), split_mode: SplitMode::SmallChunks,
            chunk_min_bytes: 8, chunk_max_bytes: 20, max_chunks: 8, record_fragments: 1,
            delay_min_ms: 1, delay_max_ms: 3, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: Some("tlshello".into()), xray_frag_lengths: Some("8-20".into()),
            xray_frag_delays: Some("1-3".into()), xray_max_split: 8,
        },
        ShapeRecipe {
            id: "s02".into(), label_fa: "برش میانه نام دامنه".into(), split_mode: SplitMode::SniMid,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 2, record_fragments: 1,
            delay_min_ms: 1, delay_max_ms: 2, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s03".into(), label_fa: "دوتکه رکورد در SNI".into(), split_mode: SplitMode::SniMid,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 2, record_fragments: 2,
            delay_min_ms: 1, delay_max_ms: 2, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s04".into(), label_fa: "بایت اول + برش SNI".into(), split_mode: SplitMode::FirstBytePlusSni,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 3, record_fragments: 1,
            delay_min_ms: 1, delay_max_ms: 3, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s05".into(), label_fa: "رکورد سه‌تکه با نسخه TLS 1.0".into(), split_mode: SplitMode::SniBracket,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 4, record_fragments: 3,
            delay_min_ms: 1, delay_max_ms: 3, first_record_version: Some(0x0301), padding_bytes: 0,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s06".into(), label_fa: "تکه‌تکه متوسط TLS".into(), split_mode: SplitMode::SmallChunks,
            chunk_min_bytes: 24, chunk_max_bytes: 48, max_chunks: 6, record_fragments: 1,
            delay_min_ms: 1, delay_max_ms: 2, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: Some("tlshello".into()), xray_frag_lengths: Some("24-48".into()),
            xray_frag_delays: Some("1-2".into()), xray_max_split: 6,
        },
        ShapeRecipe {
            id: "s07".into(), label_fa: "محاصره کامل SNI".into(), split_mode: SplitMode::SniBracket,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 4, record_fragments: 1,
            delay_min_ms: 2, delay_max_ms: 5, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s08".into(), label_fa: "رکورد چهاربخشی با تاخیر".into(), split_mode: SplitMode::SmallChunks,
            chunk_min_bytes: 16, chunk_max_bytes: 36, max_chunks: 8, record_fragments: 4,
            delay_min_ms: 2, delay_max_ms: 4, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s09".into(), label_fa: "پدینگ سبک + برش رکورد".into(), split_mode: SplitMode::SniMid,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 3, record_fragments: 2,
            delay_min_ms: 1, delay_max_ms: 3, first_record_version: None, padding_bytes: 128,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s10".into(), label_fa: "تکه‌تکه ریز پرسرعت".into(), split_mode: SplitMode::SmallChunks,
            chunk_min_bytes: 4, chunk_max_bytes: 12, max_chunks: 10, record_fragments: 1,
            delay_min_ms: 0, delay_max_ms: 2, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: Some("tlshello".into()), xray_frag_lengths: Some("4-12".into()),
            xray_frag_delays: Some("0-2".into()), xray_max_split: 10,
        },
        ShapeRecipe {
            id: "s11".into(), label_fa: "پدینگ سنگین + نسخه 1.0".into(), split_mode: SplitMode::SniBracket,
            chunk_min_bytes: 0, chunk_max_bytes: 0, max_chunks: 4, record_fragments: 2,
            delay_min_ms: 2, delay_max_ms: 5, first_record_version: Some(0x0301), padding_bytes: 256,
            xray_frag_packets: None, xray_frag_lengths: None, xray_frag_delays: None, xray_max_split: 0,
        },
        ShapeRecipe {
            id: "s12".into(), label_fa: "تکه‌تکه درشت با تاخیر".into(), split_mode: SplitMode::SmallChunks,
            chunk_min_bytes: 48, chunk_max_bytes: 96, max_chunks: 5, record_fragments: 1,
            delay_min_ms: 2, delay_max_ms: 6, first_record_version: None, padding_bytes: 0,
            xray_frag_packets: Some("tlshello".into()), xray_frag_lengths: Some("48-96".into()),
            xray_frag_delays: Some("2-6".into()), xray_max_split: 5,
        },
    ]
}

pub fn find_shape_recipe(id: &str) -> ShapeRecipe {
    let book = shape_book();
    book.iter()
        .find(|r| r.id == id)
        .cloned()
        .unwrap_or_else(|| book[0].clone())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapedChunk {
    pub data: Vec<u8>,
    pub delay_before_ms: u64,
}

pub fn shape_client_hello(raw: &[u8], recipe: &ShapeRecipe) -> Vec<ShapedChunk> {
    if raw.is_empty() {
        return vec![];
    }
    let Some(parsed) = parse_client_hello(raw) else {
        return vec![ShapedChunk {
            data: raw.to_vec(),
            delay_before_ms: 0,
        }];
    };

    // Optional TLS padding extension (0x0015)
    let mut first_record = raw[..parsed.total_length].to_vec();
    if let Some(ext_len_off) = parsed.extensions_length_offset {
        if recipe.padding_bytes > 0 && !parsed.has_padding_extension {
            let max_extra = 16_384usize.saturating_sub(parsed.record_payload_length);
            if max_extra > 4 {
                let pad_len = recipe.padding_bytes.min(max_extra - 4);
                let delta = 4 + pad_len;
                let mut padded = Vec::with_capacity(first_record.len() + delta);
                let at = parsed.extensions_end_offset;
                padded.extend_from_slice(&first_record[..at]);
                padded.extend_from_slice(&[0x00, 0x15, (pad_len >> 8) as u8, pad_len as u8]);
                padded.resize(padded.len() + pad_len, 0);
                padded.extend_from_slice(&first_record[at..]);
                let new_rec = (parsed.record_payload_length + delta) as u16;
                padded[3..5].copy_from_slice(&new_rec.to_be_bytes());
                let new_hs = parsed.handshake_length + delta;
                padded[6] = ((new_hs >> 16) & 0xFF) as u8;
                padded[7] = ((new_hs >> 8) & 0xFF) as u8;
                padded[8] = (new_hs & 0xFF) as u8;
                let prev_ext = u16::from_be_bytes([first_record[ext_len_off], first_record[ext_len_off + 1]]) as usize;
                let new_ext = (prev_ext + delta) as u16;
                padded[ext_len_off..ext_len_off + 2].copy_from_slice(&new_ext.to_be_bytes());
                first_record = padded;
            }
        }
    }

    let tail = &raw[parsed.total_length..];
    let hs = &first_record[5..];
    let orig_ver_hi = first_record[1];
    let orig_ver_lo = first_record[2];
    let sni_rel_start = parsed.sni_start.map(|s| s.saturating_sub(5));
    let sni_rel_len = parsed.sni_length;

    // Record fragmentation
    let rec_count = recipe.record_fragments.clamp(1, hs.len().max(1));
    let mut rec_cuts: Vec<usize> = Vec::new();
    if rec_count > 1 && hs.len() > 1 {
        if let Some(ss) = sni_rel_start {
            if sni_rel_len > 0 {
                let s_mid = (ss + sni_rel_len / 2).clamp(1, hs.len() - 1);
                let s_start = ss.clamp(1, hs.len() - 1);
                let s_end = (ss + sni_rel_len).clamp(1, hs.len() - 1);
                match rec_count {
                    2 => rec_cuts.push(s_mid),
                    3 => {
                        rec_cuts.push(s_start);
                        rec_cuts.push(s_mid);
                        if rec_cuts.len() < 2 {
                            rec_cuts.push(s_end);
                        }
                    }
                    _ => {
                        rec_cuts.extend_from_slice(&[s_start, s_mid, s_end]);
                    }
                }
            }
        }
        let mut step = 1usize;
        while rec_cuts.len() < rec_count - 1 && step < rec_count * 2 {
            let pt = (hs.len() * step / rec_count).clamp(1, hs.len() - 1);
            if !rec_cuts.contains(&pt) {
                rec_cuts.push(pt);
            }
            step += 1;
        }
        rec_cuts.sort_unstable();
        rec_cuts.dedup();
        rec_cuts.truncate(rec_count - 1);
    }
    let mut rec_bounds = Vec::with_capacity(rec_cuts.len() + 2);
    rec_bounds.push(0);
    rec_bounds.extend_from_slice(&rec_cuts);
    rec_bounds.push(hs.len());

    let mut wire = Vec::with_capacity(hs.len() + rec_bounds.len() * 5 + tail.len());
    let mut slice_wire_offsets = Vec::with_capacity(rec_bounds.len() - 1);
    for i in 0..rec_bounds.len() - 1 {
        let s = rec_bounds[i];
        let e = rec_bounds[i + 1];
        let len = e - s;
        slice_wire_offsets.push(wire.len());
        let (vh, vl) = if i == 0 {
            if let Some(ver) = recipe.first_record_version {
                (((ver >> 8) & 0xFF) as u8, (ver & 0xFF) as u8)
            } else {
                (orig_ver_hi, orig_ver_lo)
            }
        } else {
            (orig_ver_hi, orig_ver_lo)
        };
        wire.push(0x16);
        wire.push(vh);
        wire.push(vl);
        wire.extend_from_slice(&(len as u16).to_be_bytes());
        wire.extend_from_slice(&hs[s..e]);
    }
    wire.extend_from_slice(tail);

    let map_hs_to_wire = |off: usize| -> Option<usize> {
        for i in 0..rec_bounds.len() - 1 {
            if off >= rec_bounds[i] && off <= rec_bounds[i + 1] {
                return Some(slice_wire_offsets[i] + 5 + (off - rec_bounds[i]));
            }
        }
        None
    };

    let sni_sw = sni_rel_start.filter(|_| sni_rel_len > 0).and_then(map_hs_to_wire);
    let sni_mw = sni_rel_start
        .filter(|_| sni_rel_len > 0)
        .and_then(|s| map_hs_to_wire(s + sni_rel_len / 2));
    let sni_ew = sni_rel_start
        .filter(|_| sni_rel_len > 0)
        .and_then(|s| map_hs_to_wire(s + sni_rel_len));

    let mut rng = rand::thread_rng();
    let total = wire.len();
    let mut tcp_cuts: Vec<usize> = match recipe.split_mode {
        SplitMode::None => vec![],
        SplitMode::SniMid => vec![sni_mw.unwrap_or(total / 2)],
        SplitMode::FirstBytePlusSni => vec![1, sni_mw.unwrap_or(total / 2)],
        SplitMode::SniBracket => {
            let b: Vec<usize> = [sni_sw, sni_mw, sni_ew].into_iter().flatten().collect();
            if b.is_empty() {
                vec![total / 4, total / 2, total * 3 / 4]
            } else {
                b
            }
        }
        SplitMode::SmallChunks => {
            let min_b = recipe.chunk_min_bytes.max(1);
            let max_b = recipe.chunk_max_bytes.max(min_b);
            let max_c = recipe.max_chunks.max(2);
            let mut cuts = Vec::new();
            let mut pos = 0usize;
            while cuts.len() < max_c - 1 {
                let step = if min_b == max_b {
                    min_b
                } else {
                    rng.gen_range(min_b..=max_b)
                };
                let next = pos + step;
                if next >= total {
                    break;
                }
                cuts.push(next);
                pos = next;
            }
            cuts
        }
    };
    tcp_cuts.retain(|&c| c >= 1 && c < total);
    tcp_cuts.sort_unstable();
    tcp_cuts.dedup();

    let mut bounds = Vec::with_capacity(tcp_cuts.len() + 2);
    bounds.push(0);
    bounds.extend_from_slice(&tcp_cuts);
    bounds.push(total);

    let mut out = Vec::with_capacity(bounds.len() - 1);
    for i in 0..bounds.len() - 1 {
        let delay = if i == 0 || recipe.delay_max_ms == 0 {
            0
        } else if recipe.delay_min_ms >= recipe.delay_max_ms {
            recipe.delay_min_ms
        } else {
            rng.gen_range(recipe.delay_min_ms..=recipe.delay_max_ms)
        };
        out.push(ShapedChunk {
            data: wire[bounds[i]..bounds[i + 1]].to_vec(),
            delay_before_ms: delay,
        });
    }
    out
}

// ============================================================================
// UDP-over-TCP Relay (Mullvad 16-bit big-endian length framing)
// ============================================================================

pub fn udp2tcp_frame(payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() > 65_535 {
        return Err(anyhow!("datagram too large"));
    }
    let mut out = Vec::with_capacity(payload.len() + 2);
    out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

pub struct RunningService {
    pub local_addr: SocketAddr,
    stop_tx: watch::Sender<bool>,
    pub rx_bytes: Arc<AtomicU64>,
    pub tx_bytes: Arc<AtomicU64>,
    pub active_conns: Arc<AtomicU32>,
}

impl RunningService {
    pub fn stop(&self) {
        let _ = self.stop_tx.send(true);
    }

    pub fn is_running(&self) -> bool {
        !*self.stop_tx.borrow()
    }
}

/// Real loopback ShapingRelay forwarding TCP to `remote_addr` while applying `HelloShaper` to ClientHello.
pub async fn start_shaping_relay(
    bind_addr: SocketAddr,
    remote_addr: SocketAddr,
    recipe: ShapeRecipe,
) -> Result<RunningService> {
    let listener = TcpListener::bind(bind_addr).await?;
    let local_addr = listener.local_addr()?;
    let (stop_tx, mut stop_rx) = watch::channel(false);
    let rx_bytes = Arc::new(AtomicU64::new(0));
    let tx_bytes = Arc::new(AtomicU64::new(0));
    let active_conns = Arc::new(AtomicU32::new(0));
    let rx_c = rx_bytes.clone();
    let tx_c = tx_bytes.clone();
    let ac_c = active_conns.clone();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() { break; }
                }
                res = listener.accept() => {
                    let Ok((mut client, _)) = res else { continue; };
                    let recipe = recipe.clone();
                    let rx_b = rx_c.clone();
                    let tx_b = tx_c.clone();
                    let ac = ac_c.clone();
                    tokio::spawn(async move {
                        ac.fetch_add(1, Ordering::Relaxed);
                        let _ = handle_shaped_conn(&mut client, remote_addr, &recipe, &rx_b, &tx_b).await;
                        ac.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            }
        }
    });

    Ok(RunningService {
        local_addr,
        stop_tx,
        rx_bytes,
        tx_bytes,
        active_conns,
    })
}

async fn handle_shaped_conn(
    client: &mut TcpStream,
    remote_addr: SocketAddr,
    recipe: &ShapeRecipe,
    rx_bytes: &AtomicU64,
    tx_bytes: &AtomicU64,
) -> Result<()> {
    let mut remote = tokio::time::timeout(Duration::from_secs(8), TcpStream::connect(remote_addr)).await??;
    let _ = remote.set_nodelay(true);
    let mut first = vec![0u8; 16_384];
    let n = tokio::time::timeout(Duration::from_secs(5), client.read(&mut first)).await??;
    if n == 0 {
        return Ok(());
    }
    let chunks = shape_client_hello(&first[..n], recipe);
    for ch in chunks {
        if ch.delay_before_ms > 0 {
            tokio::time::sleep(Duration::from_millis(ch.delay_before_ms)).await;
        }
        remote.write_all(&ch.data).await?;
        remote.flush().await?;
        tx_bytes.fetch_add(ch.data.len() as u64, Ordering::Relaxed);
    }
    let (up, down) = tokio::io::copy_bidirectional(client, &mut remote).await?;
    tx_bytes.fetch_add(up, Ordering::Relaxed);
    rx_bytes.fetch_add(down, Ordering::Relaxed);
    Ok(())
}

// ============================================================================
// SOCKS5 + HTTP CONNECT Local Proxy Server (with direct routing, shaping, split & stats)
// ============================================================================

#[derive(Clone)]
pub struct ProxyConfig {
    pub bind_addr: SocketAddr,
    pub iran_direct: bool,
    pub block_trackers: bool,
    pub block_quic: bool,
    pub direct_domains: Vec<String>,
    pub shape_recipe: Option<ShapeRecipe>,
    pub upstream_socks: Option<SocketAddr>,
    pub auth: Option<(String, String)>,
    pub safe_test_mode: bool,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:0".parse().unwrap(),
            iran_direct: true,
            block_trackers: false,
            block_quic: false,
            direct_domains: vec![],
            shape_recipe: None,
            upstream_socks: None,
            auth: None,
            safe_test_mode: false,
        }
    }
}

pub fn is_tracker_domain(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    const TRACKERS: &[&str] = &[
        "doubleclick.net",
        "googlesyndication.com",
        "googleadservices.com",
        "google-analytics.com",
        "googletagmanager.com",
        "analytics.google.com",
        "ads.facebook.com",
        "pixel.facebook.com",
        "graph.instagram.com",
        "telemetry.microsoft.com",
        "ads.tiktok.com",
        "analytics.yahoo.com",
        "scorecardresearch.com",
        "taboola.com",
        "outbrain.com",
        "criteo.com",
        "mixpanel.com",
        "hotjar.com",
        "appsflyer.com",
        "adjust.com",
        "branch.io",
        "sentry.io",
    ];
    TRACKERS.iter().any(|t| h == *t || h.ends_with(&format!(".{t}")))
}

pub fn is_iran_domain(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    h == "ir"
        || h.ends_with(".ir")
        || h.ends_with(".xn--mgba3a4f16a")
        || matches!(
            h.as_str(),
            "digikala.com" | "aparat.com" | "shaparak.ir" | "snapp.ir" | "divar.ir" | "telewebion.com"
        )
}

pub async fn start_socks5_server(cfg: ProxyConfig, logs: LogStore) -> Result<RunningService> {
    let listener = TcpListener::bind(cfg.bind_addr).await?;
    let local_addr = listener.local_addr()?;
    let (stop_tx, mut stop_rx) = watch::channel(false);
    let rx_bytes = Arc::new(AtomicU64::new(0));
    let tx_bytes = Arc::new(AtomicU64::new(0));
    let active_conns = Arc::new(AtomicU32::new(0));
    let rx_c = rx_bytes.clone();
    let tx_c = tx_bytes.clone();
    let ac_c = active_conns.clone();
    let cfg = Arc::new(cfg);

    logs.info("SOCKS5", format!("SOCKS5 listening on {local_addr}"));
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() { break; }
                }
                res = listener.accept() => {
                    let Ok((stream, _)) = res else { continue; };
                    let cfg = cfg.clone();
                    let rx_b = rx_c.clone();
                    let tx_b = tx_c.clone();
                    let ac = ac_c.clone();
                    let logs = logs.clone();
                    tokio::spawn(async move {
                        ac.fetch_add(1, Ordering::Relaxed);
                        if let Err(e) = handle_socks5_client(stream, &cfg, &rx_b, &tx_b).await {
                            logs.debug("SOCKS5", format!("conn ended: {e}"));
                        }
                        ac.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            }
        }
    });

    Ok(RunningService {
        local_addr,
        stop_tx,
        rx_bytes,
        tx_bytes,
        active_conns,
    })
}

async fn handle_socks5_client(
    mut client: TcpStream,
    cfg: &ProxyConfig,
    rx_bytes: &AtomicU64,
    tx_bytes: &AtomicU64,
) -> Result<()> {
    let mut head = [0u8; 2];
    client.read_exact(&mut head).await?;
    if head[0] != 0x05 {
        return Err(anyhow!("unsupported socks version"));
    }
    let mut methods = vec![0u8; head[1] as usize];
    client.read_exact(&mut methods).await?;
    if let Some((ref u, ref p)) = cfg.auth {
        if !methods.contains(&0x02) {
            client.write_all(&[0x05, 0xFF]).await?;
            return Err(anyhow!("auth required"));
        }
        client.write_all(&[0x05, 0x02]).await?;
        let mut ah = [0u8; 2];
        client.read_exact(&mut ah).await?;
        let mut ub = vec![0u8; ah[1] as usize];
        client.read_exact(&mut ub).await?;
        let pl = client.read_u8().await? as usize;
        let mut pb = vec![0u8; pl];
        client.read_exact(&mut pb).await?;
        if ub != u.as_bytes() || pb != p.as_bytes() {
            client.write_all(&[0x01, 0x01]).await?;
            return Err(anyhow!("invalid socks auth"));
        }
        client.write_all(&[0x01, 0x00]).await?;
    } else {
        client.write_all(&[0x05, 0x00]).await?;
    }

    let mut req = [0u8; 4];
    client.read_exact(&mut req).await?;
    if req[0] != 0x05 || req[1] != 0x01 {
        client
            .write_all(&[0x05, 0x07, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
            .await?;
        return Err(anyhow!("only CONNECT supported"));
    }
    let host = match req[3] {
        0x01 => {
            let mut ip = [0u8; 4];
            client.read_exact(&mut ip).await?;
            Ipv4Addr::from(ip).to_string()
        }
        0x03 => {
            let len = client.read_u8().await? as usize;
            let mut d = vec![0u8; len];
            client.read_exact(&mut d).await?;
            String::from_utf8_lossy(&d).into_owned()
        }
        0x04 => {
            let mut ip = [0u8; 16];
            client.read_exact(&mut ip).await?;
            Ipv6Addr::from(ip).to_string()
        }
        _ => return Err(anyhow!("unsupported atyp")),
    };
    let port = client.read_u16().await?;

    if cfg.block_trackers && is_tracker_domain(&host) {
        client
            .write_all(&[0x05, 0x02, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
            .await?;
        return Err(anyhow!("blocked tracker {host}"));
    }

    let bypass = should_bypass(&host, cfg);
    let mut remote = if let (false, Some(up)) = (bypass, cfg.upstream_socks) {
        dial_via_upstream_socks(up, &host, port).await?
    } else {
        tokio::time::timeout(
            Duration::from_secs(10),
            TcpStream::connect((host.as_str(), port)),
        )
        .await??
    };
    let _ = remote.set_nodelay(true);
    client
        .write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
        .await?;

    // Apply optional HelloShaper on outbound direct TLS ClientHello.
    if let Some(ref recipe) = cfg.shape_recipe {
        if port == 443 || bypass {
            let mut peek = [0u8; 4096];
            if let Ok(Ok(n)) = tokio::time::timeout(Duration::from_millis(500), client.read(&mut peek)).await {
                if n > 0 {
                    let chunks = shape_client_hello(&peek[..n], recipe);
                    for ch in chunks {
                        if ch.delay_before_ms > 0 {
                            tokio::time::sleep(Duration::from_millis(ch.delay_before_ms)).await;
                        }
                        remote.write_all(&ch.data).await?;
                        tx_bytes.fetch_add(ch.data.len() as u64, Ordering::Relaxed);
                    }
                    remote.flush().await?;
                }
            }
        }
    }

    let (up, down) = tokio::io::copy_bidirectional(&mut client, &mut remote).await?;
    tx_bytes.fetch_add(up, Ordering::Relaxed);
    rx_bytes.fetch_add(down, Ordering::Relaxed);
    Ok(())
}

fn should_bypass(host: &str, cfg: &ProxyConfig) -> bool {
    if let Ok(ip) = host.parse::<IpAddr>() {
        if OfflineGeoIp::is_private(ip) {
            return true;
        }
        if cfg.iran_direct && OfflineGeoIp::global().is_iran(ip) {
            return true;
        }
    }
    if cfg.iran_direct && is_iran_domain(host) {
        return true;
    }
    let lower = host.to_ascii_lowercase();
    cfg.direct_domains.iter().any(|d| {
        let d = d.trim().to_ascii_lowercase();
        !d.is_empty() && (lower == d || lower.ends_with(&format!(".{d}")))
    })
}

async fn dial_via_upstream_socks(up: SocketAddr, host: &str, port: u16) -> Result<TcpStream> {
    let mut s = tokio::time::timeout(Duration::from_secs(8), TcpStream::connect(up)).await??;
    s.write_all(&[0x05, 0x01, 0x00]).await?;
    let mut rep = [0u8; 2];
    s.read_exact(&mut rep).await?;
    if rep != [0x05, 0x00] {
        return Err(anyhow!("upstream socks greeting failed"));
    }
    let mut req = Vec::with_capacity(host.len() + 7);
    req.extend_from_slice(&[0x05, 0x01, 0x00, 0x03, host.len() as u8]);
    req.extend_from_slice(host.as_bytes());
    req.extend_from_slice(&port.to_be_bytes());
    s.write_all(&req).await?;
    let mut hdr = [0u8; 4];
    s.read_exact(&mut hdr).await?;
    if hdr[1] != 0x00 {
        return Err(anyhow!("upstream socks connect failed: {}", hdr[1]));
    }
    match hdr[3] {
        0x01 => {
            let mut b = [0u8; 6];
            s.read_exact(&mut b).await?;
        }
        0x03 => {
            let l = s.read_u8().await? as usize;
            let mut b = vec![0u8; l + 2];
            s.read_exact(&mut b).await?;
        }
        0x04 => {
            let mut b = [0u8; 18];
            s.read_exact(&mut b).await?;
        }
        _ => {}
    }
    Ok(s)
}

/// Real HTTP / HTTPS CONNECT proxy sharing Blackdey's routing & counters.
pub async fn start_http_proxy(cfg: ProxyConfig, logs: LogStore) -> Result<RunningService> {
    let listener = TcpListener::bind(cfg.bind_addr).await?;
    let local_addr = listener.local_addr()?;
    let (stop_tx, mut stop_rx) = watch::channel(false);
    let rx_bytes = Arc::new(AtomicU64::new(0));
    let tx_bytes = Arc::new(AtomicU64::new(0));
    let active_conns = Arc::new(AtomicU32::new(0));
    let rx_c = rx_bytes.clone();
    let tx_c = tx_bytes.clone();
    let ac_c = active_conns.clone();
    let cfg = Arc::new(cfg);
    logs.info("HTTP-PROXY", format!("HTTP proxy listening on {local_addr}"));
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() { break; }
                }
                res = listener.accept() => {
                    let Ok((stream, _)) = res else { continue; };
                    let cfg = cfg.clone();
                    let rx_b = rx_c.clone();
                    let tx_b = tx_c.clone();
                    let ac = ac_c.clone();
                    tokio::spawn(async move {
                        ac.fetch_add(1, Ordering::Relaxed);
                        let _ = handle_http_proxy_conn(stream, &cfg, &rx_b, &tx_b).await;
                        ac.fetch_sub(1, Ordering::Relaxed);
                    });
                }
            }
        }
    });
    Ok(RunningService {
        local_addr,
        stop_tx,
        rx_bytes,
        tx_bytes,
        active_conns,
    })
}

async fn handle_http_proxy_conn(
    mut client: TcpStream,
    cfg: &ProxyConfig,
    rx_bytes: &AtomicU64,
    tx_bytes: &AtomicU64,
) -> Result<()> {
    let mut buf = vec![0u8; 8192];
    let n = client.read(&mut buf).await?;
    if n == 0 {
        return Ok(());
    }
    let req_str = String::from_utf8_lossy(&buf[..n]);
    let first_line = req_str.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");

    if let Some((ref u, ref p)) = cfg.auth {
        let expected = format!("Basic {}", crate::crypto::encode_base64(format!("{u}:{p}").as_bytes()));
        let ok = req_str.lines().any(|l| {
            l.to_ascii_lowercase().starts_with("proxy-authorization:")
                && l.split_once(':').map(|(_, v)| v.trim() == expected).unwrap_or(false)
        });
        if !ok {
            client.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"Blackdey\"\r\nContent-Length: 0\r\n\r\n").await?;
            return Ok(());
        }
    }

    if method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = target.rsplit_once(':').unwrap_or((target, "443"));
        let host = host.trim_matches(|c| c == '[' || c == ']');
        let port: u16 = port.parse().unwrap_or(443);
        if cfg.block_trackers && is_tracker_domain(host) {
            client.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n").await?;
            return Ok(());
        }
        let bypass = should_bypass(host, cfg);
        let mut remote = if let (false, Some(up)) = (bypass, cfg.upstream_socks) {
            dial_via_upstream_socks(up, host, port).await?
        } else {
            tokio::time::timeout(Duration::from_secs(10), TcpStream::connect((host, port))).await??
        };
        client
            .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .await?;
        let (up, down) = tokio::io::copy_bidirectional(&mut client, &mut remote).await?;
        tx_bytes.fetch_add(up, Ordering::Relaxed);
        rx_bytes.fetch_add(down, Ordering::Relaxed);
    } else if let Ok(url) = url::Url::parse(target) {
        let host = url.host_str().unwrap_or("");
        let port = url.port_or_known_default().unwrap_or(80);
        if cfg.block_trackers && is_tracker_domain(host) {
            client.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n").await?;
            return Ok(());
        }
        let bypass = should_bypass(host, cfg);
        let mut remote = if let (false, Some(up)) = (bypass, cfg.upstream_socks) {
            dial_via_upstream_socks(up, host, port).await?
        } else {
            tokio::time::timeout(Duration::from_secs(10), TcpStream::connect((host, port))).await??
        };
        remote.write_all(&buf[..n]).await?;
        tx_bytes.fetch_add(n as u64, Ordering::Relaxed);
        let (up, down) = tokio::io::copy_bidirectional(&mut client, &mut remote).await?;
        tx_bytes.fetch_add(up, Ordering::Relaxed);
        rx_bytes.fetch_add(down, Ordering::Relaxed);
    } else {
        client
            .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n")
            .await?;
    }
    Ok(())
}

// ============================================================================
// GameDNS Packet Codec + Racing UDP DNS Forwarder
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsPacketQuery {
    pub src_ip: [u8; 4],
    pub dst_ip: [u8; 4],
    pub src_port: u16,
    pub dst_port: u16,
    pub payload: Vec<u8>,
}

/// Port of `GameDnsPacket.kt`.
pub fn parse_ipv4_dns_query(packet: &[u8]) -> Option<DnsPacketQuery> {
    if packet.len() < 28 {
        return None;
    }
    let version = (packet[0] >> 4) & 0xF;
    if version != 4 {
        return None;
    }
    let ihl = ((packet[0] & 0xF) as usize) * 4;
    if ihl < 20 || packet.len() < ihl + 8 {
        return None;
    }
    if packet[9] != 17 {
        return None;
    }
    let flags_frag = u16::from_be_bytes([packet[6], packet[7]]);
    if flags_frag & 0x3FFF != 0 {
        return None;
    }
    let total = u16::from_be_bytes([packet[2], packet[3]]) as usize;
    let end = total.min(packet.len());
    let src_port = u16::from_be_bytes([packet[ihl], packet[ihl + 1]]);
    let dst_port = u16::from_be_bytes([packet[ihl + 2], packet[ihl + 3]]);
    if dst_port != 53 {
        return None;
    }
    let udp_len = u16::from_be_bytes([packet[ihl + 4], packet[ihl + 5]]) as usize;
    let payload_end = end.min(ihl + udp_len);
    if payload_end <= ihl + 8 {
        return None;
    }
    let mut src_ip = [0u8; 4];
    let mut dst_ip = [0u8; 4];
    src_ip.copy_from_slice(&packet[12..16]);
    dst_ip.copy_from_slice(&packet[16..20]);
    Some(DnsPacketQuery {
        src_ip,
        dst_ip,
        src_port,
        dst_port,
        payload: packet[ihl + 8..payload_end].to_vec(),
    })
}

pub fn build_ipv4_dns_response(q: &DnsPacketQuery, answer: &[u8]) -> Vec<u8> {
    let udp_len = 8 + answer.len();
    let total = 20 + udp_len;
    let mut p = vec![0u8; total];
    p[0] = 0x45;
    p[2..4].copy_from_slice(&(total as u16).to_be_bytes());
    p[6..8].copy_from_slice(&0x4000u16.to_be_bytes());
    p[8] = 64;
    p[9] = 17;
    p[12..16].copy_from_slice(&q.dst_ip);
    p[16..20].copy_from_slice(&q.src_ip);
    let csum = ipv4_checksum(&p[..20]);
    p[10..12].copy_from_slice(&csum.to_be_bytes());
    p[20..22].copy_from_slice(&q.dst_port.to_be_bytes());
    p[22..24].copy_from_slice(&q.src_port.to_be_bytes());
    p[24..26].copy_from_slice(&(udp_len as u16).to_be_bytes());
    p[28..].copy_from_slice(answer);
    p
}

pub fn ipv4_checksum(buf: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i + 1 < buf.len() {
        sum += u16::from_be_bytes([buf[i], buf[i + 1]]) as u32;
        i += 2;
    }
    if buf.len() % 2 == 1 {
        sum += (buf[buf.len() - 1] as u32) << 8;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameDnsProvider {
    pub id: String,
    pub name: String,
    pub primary: String,
    pub secondary: String,
    pub latency_ms: Option<u64>,
    pub region: String,
}

pub fn game_dns_catalog() -> Vec<GameDnsProvider> {
    vec![
        GameDnsProvider { id: "shecan".into(), name: "Shecan".into(), primary: "178.22.122.100".into(), secondary: "185.51.200.2".into(), latency_ms: None, region: "IR".into() },
        GameDnsProvider { id: "electro".into(), name: "Electro".into(), primary: "78.157.42.100".into(), secondary: "78.157.42.101".into(), latency_ms: None, region: "IR".into() },
        GameDnsProvider { id: "radar".into(), name: "Radar Game".into(), primary: "10.202.10.10".into(), secondary: "10.202.10.11".into(), latency_ms: None, region: "IR".into() },
        GameDnsProvider { id: "403".into(), name: "403.online".into(), primary: "10.202.10.202".into(), secondary: "10.202.10.102".into(), latency_ms: None, region: "IR".into() },
        GameDnsProvider { id: "cloudflare".into(), name: "Cloudflare".into(), primary: "1.1.1.1".into(), secondary: "1.0.0.1".into(), latency_ms: None, region: "Global".into() },
        GameDnsProvider { id: "google".into(), name: "Google".into(), primary: "8.8.8.8".into(), secondary: "8.8.4.4".into(), latency_ms: None, region: "Global".into() },
        GameDnsProvider { id: "quad9".into(), name: "Quad9".into(), primary: "9.9.9.9".into(), secondary: "149.112.112.112".into(), latency_ms: None, region: "Global".into() },
        GameDnsProvider { id: "adguard".into(), name: "AdGuard".into(), primary: "94.140.14.14".into(), secondary: "94.140.15.15".into(), latency_ms: None, region: "Global".into() },
        GameDnsProvider { id: "opendns".into(), name: "OpenDNS".into(), primary: "208.67.222.222".into(), secondary: "208.67.220.220".into(), latency_ms: None, region: "Global".into() },
        GameDnsProvider { id: "nextdns".into(), name: "NextDNS".into(), primary: "45.90.28.0".into(), secondary: "45.90.30.0".into(), latency_ms: None, region: "Global".into() },
    ]
}

/// Real UDP DNS proxy forwarding queries to an upstream resolver.
pub async fn start_game_dns_server(
    bind_addr: SocketAddr,
    upstream_ip: String,
    logs: LogStore,
) -> Result<RunningService> {
    let sock = Arc::new(UdpSocket::bind(bind_addr).await?);
    let local_addr = sock.local_addr()?;
    let upstream: SocketAddr = if upstream_ip.contains(':') {
        upstream_ip.parse().unwrap_or_else(|_| "1.1.1.1:53".parse().unwrap())
    } else {
        format!("{upstream_ip}:53")
            .parse()
            .unwrap_or_else(|_| "1.1.1.1:53".parse().unwrap())
    };
    let (stop_tx, mut stop_rx) = watch::channel(false);
    let rx_bytes = Arc::new(AtomicU64::new(0));
    let tx_bytes = Arc::new(AtomicU64::new(0));
    let active_conns = Arc::new(AtomicU32::new(0));
    let rx_c = rx_bytes.clone();
    let tx_c = tx_bytes.clone();
    let sock_c = sock.clone();
    let running = Arc::new(AtomicBool::new(true));
    logs.info("GAMEDNS", format!("Game DNS UDP listening on {local_addr} -> {upstream}"));

    tokio::spawn(async move {
        let mut buf = [0u8; 4096];
        loop {
            tokio::select! {
                _ = stop_rx.changed() => {
                    if *stop_rx.borrow() {
                        running.store(false, Ordering::Relaxed);
                        break;
                    }
                }
                res = sock_c.recv_from(&mut buf) => {
                    let Ok((n, client)) = res else { continue; };
                    tx_c.fetch_add(n as u64, Ordering::Relaxed);
                    let query = buf[..n].to_vec();
                    let s = sock_c.clone();
                    let rxb = rx_c.clone();
                    tokio::spawn(async move {
                        if let Ok(up_sock) = UdpSocket::bind("0.0.0.0:0").await {
                            if up_sock.send_to(&query, upstream).await.is_ok() {
                                let mut resp = [0u8; 4096];
                                if let Ok(Ok((rn, _))) = tokio::time::timeout(
                                    Duration::from_secs(3),
                                    up_sock.recv_from(&mut resp),
                                ).await {
                                    let _ = s.send_to(&resp[..rn], client).await;
                                    rxb.fetch_add(rn as u64, Ordering::Relaxed);
                                }
                            }
                        }
                    });
                }
            }
        }
    });

    Ok(RunningService {
        local_addr,
        stop_tx,
        rx_bytes,
        tx_bytes,
        active_conns,
    })
}

/// Measure real UDP DNS query latency for `server_ip`.
pub async fn probe_dns_latency(server_ip: &str) -> Option<u64> {
    let addr: SocketAddr = format!("{server_ip}:53").parse().ok()?;
    let sock = UdpSocket::bind("0.0.0.0:0").await.ok()?;
    // Standard DNS query for "example.com" A record
    let pkt: [u8; 29] = [
        0x12, 0x34, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0,
        0x00, 0x01, 0x00, 0x01,
    ];
    let t0 = Instant::now();
    sock.send_to(&pkt, addr).await.ok()?;
    let mut buf = [0u8; 512];
    let res = tokio::time::timeout(Duration::from_millis(2000), sock.recv_from(&mut buf)).await;
    if let Ok(Ok((n, _))) = res {
        if n >= 12 {
            return Some(t0.elapsed().as_millis() as u64);
        }
    }
    None
}
