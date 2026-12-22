pub mod assets;
pub mod crypto;
pub mod desktop;
pub mod engine_mode;
pub mod engines;
pub mod firewall;
pub mod i18n;
pub mod logging;
pub mod profiles;
pub mod proxy;
pub mod scanner;
pub mod core;
pub mod settings;
pub mod state;

pub use crate::core::{build_countries_list, AppCore, CoreEvent, CountryInfo};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{generate_ed25519_keypair, sign_ed25519, SecretBox};
    use crate::engine_mode::EngineMode;
    use crate::firewall::{inject_dnstt_resolver, inject_opera_args, inject_webtunnel_line, FirewallApplied, FirewallEngine};
    use crate::i18n::{gregorian_to_jalali, isolate_punctuated_latin, jalali_to_gregorian, I18nDict};
    use crate::profiles::{parse_profile_uri, parse_subscription_content, OfflineGeoIp, SubscriptionRemarkInfo};
    use crate::proxy::{build_ipv4_dns_response, find_shape_recipe, parse_client_hello, parse_ipv4_dns_query, shape_client_hello, start_http_proxy, start_socks5_server, udp2tcp_frame, DnsPacketQuery, ProxyConfig};
    use crate::scanner::{apply_sni_to_uri, run_loopback_speedtest};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};

    #[test]
    fn all_26_engines_roundtrip() {
        assert_eq!(EngineMode::ALL.len(), 26);
        for m in EngineMode::ALL {
            assert_eq!(EngineMode::by_id(m.id()), Some(*m));
        }
        assert_eq!(EngineMode::by_id("uac_pow"), Some(EngineMode::UacPow));
        assert_eq!(EngineMode::by_id("act_hitch"), Some(EngineMode::UacDirect));
        assert!(EngineMode::is_legacy_id("uac_pow"));
    }

    #[test]
    fn ed25519_manifest_signature_and_rollback_guard() {
        let (sk, vk) = generate_ed25519_keypair();
        let pub_b64 = crypto::encode_base64(vk.as_bytes());
        let manifest = r#"{"schema":1,"serial":100,"version":"1.0.5","engines":[{"id":"geph","version":"0.5.5","abi":"linux-x86_64","lib":"geph5-client","file":"blackdey-engine-geph.bin","size":1024,"sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","urls":[]}]}"#;
        let sig = sign_ed25519(&sk, manifest.as_bytes());
        let sig_b64 = crypto::encode_base64(&sig);
        let parsed = engines::addon::SignedEngineManifest::verify_and_parse(
            manifest.as_bytes(),
            sig_b64.as_bytes(),
            &pub_b64,
            50,
        )
        .unwrap();
        assert_eq!(parsed.engines.len(), 1);
        assert!(engines::addon::SignedEngineManifest::verify_and_parse(
            manifest.as_bytes(),
            sig_b64.as_bytes(),
            &pub_b64,
            101,
        )
        .is_err());
        let bad = manifest.replace("1024", "1025");
        assert!(engines::addon::SignedEngineManifest::verify_and_parse(
            bad.as_bytes(),
            sig_b64.as_bytes(),
            &pub_b64,
            50,
        )
        .is_err());
    }

    #[test]
    fn secret_box_aes_gcm_roundtrip() {
        let key = [7u8; 32];
        let sb = SecretBox::from_bytes(key);
        let ct = sb.encrypt(b"blackdey-top-secret").unwrap();
        assert_ne!(&ct, b"blackdey-top-secret");
        assert_eq!(sb.decrypt(&ct).unwrap(), b"blackdey-top-secret");
    }

    #[test]
    fn profile_uri_and_subscription_remarks_parse() {
        let vless = "vless://11111111-1111-1111-1111-111111111111@de.example.com:443?security=reality&pbk=abc&sid=01&sni=www.google.com#🇩🇪%20Frankfurt%20WS";
        let p = parse_profile_uri(vless).unwrap();
        assert_eq!(p.server, "de.example.com");
        assert_eq!(p.security, "reality");
        assert_eq!(p.country_code, "DE");

        let vmess_json = r#"{"add":"nl.example.com","port":"443","id":"22222222-2222-2222-2222-222222222222","net":"ws","tls":"tls","ps":"Amsterdam"}"#;
        let vmess = format!("vmess://{}", crypto::encode_base64(vmess_json.as_bytes()));
        let (batch, bad) = parse_subscription_content(&format!("{vless}\n{vmess}\n"));
        assert_eq!(batch.len(), 2);
        assert_eq!(bad, 0);

        let info = SubscriptionRemarkInfo::parse_remarks(
            &["📊 19.5 GB / 50 GB".into(), "انقضا: 1405/09/10".into()],
            1_760_000_000_000,
        )
        .unwrap();
        assert!(info.used_bytes.unwrap() > 19_000_000_000);
        assert!(info.total_bytes.unwrap() > 49_000_000_000);
        assert!(info.expire_epoch_secs.is_some());
    }

    #[test]
    fn jalali_and_bidi_and_i18n_and_geoip_and_assets() {
        let (gy, gm, gd) = jalali_to_gregorian(1405, 9, 10);
        assert_eq!(gregorian_to_jalali(gy, gm, gd), (1405, 9, 10));
        let iso = isolate_punctuated_latin("سایت‌های ایرانی (.ir) مستقیم");
        assert!(iso.contains('\u{2066}'));
        assert!(iso.contains('\u{2069}'));
        assert!(I18nDict::global().count().0 > 500);
        assert!(OfflineGeoIp::global().stats().0 > 1000);
        assert!(assets::Assets::get("map/world50.bin").is_some());
        assert!(!engines::configs::load_amnezia_pool().is_empty());
        assert!(!engines::configs::load_outline_pool().is_empty());
        assert!(!engines::configs::load_vpngate_servers(20).is_empty());
        assert!(!engines::configs::load_webtunnel_bridges().is_empty());
    }

    #[test]
    fn tls_hello_shaper_and_firewall_and_sni_and_dns_packet() {
        let sni = b"example.com";
        let mut ext = Vec::new();
        ext.extend_from_slice(&[0x00, 0x00]);
        let list_len = 3 + sni.len();
        ext.extend_from_slice(&((list_len + 2) as u16).to_be_bytes());
        ext.extend_from_slice(&(list_len as u16).to_be_bytes());
        ext.push(0x00);
        ext.extend_from_slice(&(sni.len() as u16).to_be_bytes());
        ext.extend_from_slice(sni);

        let mut hs = Vec::new();
        hs.extend_from_slice(&[0x03, 0x03]);
        hs.extend_from_slice(&[0xAA; 32]);
        hs.push(0x00);
        hs.extend_from_slice(&[0x00, 0x02, 0x13, 0x01]);
        hs.extend_from_slice(&[0x01, 0x00]);
        hs.extend_from_slice(&(ext.len() as u16).to_be_bytes());
        hs.extend_from_slice(&ext);

        let mut rec = Vec::new();
        rec.push(0x16);
        rec.extend_from_slice(&[0x03, 0x01]);
        rec.extend_from_slice(&((hs.len() + 4) as u16).to_be_bytes());
        rec.push(0x01);
        let hl = hs.len();
        rec.extend_from_slice(&[(hl >> 16) as u8, (hl >> 8) as u8, hl as u8]);
        rec.extend_from_slice(&hs);

        let parsed = parse_client_hello(&rec).unwrap();
        assert_eq!(parsed.sni_host.as_deref(), Some("example.com"));
        let chunks = shape_client_hello(&rec, &find_shape_recipe("s05"));
        assert!(chunks.len() >= 2);
        let total: usize = chunks.iter().map(|c| c.data.len()).sum();
        assert!(total > rec.len());

        assert_eq!(udp2tcp_frame(b"hello").unwrap(), vec![0x00, 0x05, b'h', b'e', b'l', b'l', b'o']);

        let fw = FirewallApplied {
            engine: FirewallEngine::Opera.id().into(),
            operator: "mci".into(),
            sni: Some("cdn.example.com".into()),
            host: Some("1.2.3.4".into()),
            port: 8443,
        };
        assert!(inject_opera_args(&[], &fw).contains(&"-fake-SNI".to_string()));
        assert!(inject_webtunnel_line("webtunnel 1.2.3.4:443 FP url=https://a", "front.com").contains("servername=front.com"));
        assert_eq!(inject_dnstt_resolver("https://dns.google/dns-query", &fw), "https://1.2.3.4:8443/dns-query");

        let sni_res = apply_sni_to_uri("vless://11111111-1111-1111-1111-111111111111@old.com:443?sni=old.com#Test", "new.com", Some("162.159.192.1")).unwrap();
        assert!(sni_res.updated_uri.contains("162.159.192.1"));
        assert!(sni_res.updated_uri.contains("sni=new.com"));

        let q = DnsPacketQuery {
            src_ip: [10, 0, 0, 2],
            dst_ip: [1, 1, 1, 1],
            src_port: 55555,
            dst_port: 53,
            payload: b"dnsq".to_vec(),
        };
        let resp = build_ipv4_dns_response(&q, b"dnsa");
        assert_eq!(resp[0], 0x45);
        assert!(parse_ipv4_dns_query(&resp).is_none());
        let mut req_pkt = resp.clone();
        req_pkt[20..22].copy_from_slice(&55555u16.to_be_bytes());
        req_pkt[22..24].copy_from_slice(&53u16.to_be_bytes());
        assert_eq!(parse_ipv4_dns_query(&req_pkt).unwrap().payload, b"dnsa");
    }

    #[tokio::test]
    async fn socks5_and_http_proxy_and_speedtest_end_to_end() {
        let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let echo_addr = echo.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = echo.accept().await {
                tokio::spawn(async move {
                    let mut buf = [0u8; 256];
                    if let Ok(n) = s.read(&mut buf).await {
                        let _ = s.write_all(&buf[..n]).await;
                    }
                });
            }
        });

        let logs = logging::LogStore::default();
        let socks = start_socks5_server(ProxyConfig::default(), logs.clone()).await.unwrap();
        let http = start_http_proxy(
            ProxyConfig {
                upstream_socks: Some(socks.local_addr),
                ..Default::default()
            },
            logs,
        )
        .await
        .unwrap();

        let mut c = TcpStream::connect(socks.local_addr).await.unwrap();
        c.write_all(&[0x05, 0x01, 0x00]).await.unwrap();
        let mut r = [0u8; 2];
        c.read_exact(&mut r).await.unwrap();
        assert_eq!(r, [0x05, 0x00]);
        let mut req = vec![0x05, 0x01, 0x00, 0x01, 127, 0, 0, 1];
        req.extend_from_slice(&echo_addr.port().to_be_bytes());
        c.write_all(&req).await.unwrap();
        let mut rep = [0u8; 10];
        c.read_exact(&mut rep).await.unwrap();
        assert_eq!(rep[1], 0x00);
        c.write_all(b"ping-blackdey").await.unwrap();
        let mut out = [0u8; 13];
        c.read_exact(&mut out).await.unwrap();
        assert_eq!(&out, b"ping-blackdey");

        let mut hc = TcpStream::connect(http.local_addr).await.unwrap();
        let req_s = format!("CONNECT 127.0.0.1:{} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", echo_addr.port(), echo_addr.port());
        hc.write_all(req_s.as_bytes()).await.unwrap();
        let mut hbuf = [0u8; 64];
        let n = hc.read(&mut hbuf).await.unwrap();
        assert!(std::str::from_utf8(&hbuf[..n]).unwrap().contains("200 Connection Established"));
        hc.write_all(b"http-ok").await.unwrap();
        let mut hout = [0u8; 7];
        hc.read_exact(&mut hout).await.unwrap();
        assert_eq!(&hout, b"http-ok");

        socks.stop();
        http.stop();

        let sp = run_loopback_speedtest(false, None, |_, _, _| {}).await.unwrap();
        assert!(sp.down_mbps > 0.0);
        assert!(sp.up_mbps > 0.0);
    }
}
