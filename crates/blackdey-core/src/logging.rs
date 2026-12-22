use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp_ms: i64,
    pub time_str: String,
    pub level: LogLevel,
    pub source: String,
    pub message: String,
}

#[derive(Clone)]
pub struct LogStore {
    inner: Arc<Mutex<LogInner>>,
    tx: broadcast::Sender<LogEntry>,
}

struct LogInner {
    next_id: u64,
    entries: VecDeque<LogEntry>,
    max_entries: usize,
}

impl Default for LogStore {
    fn default() -> Self {
        Self::new(2000)
    }
}

impl LogStore {
    pub fn new(max_entries: usize) -> Self {
        let (tx, _) = broadcast::channel(512);
        Self {
            inner: Arc::new(Mutex::new(LogInner {
                next_id: 1,
                entries: VecDeque::with_capacity(max_entries.min(2048)),
                max_entries,
            })),
            tx,
        }
    }

    pub fn append(&self, level: LogLevel, source: impl Into<String>, message: impl Into<String>) -> LogEntry {
        let now = Utc::now();
        let entry = {
            let mut g = self.inner.lock().unwrap();
            let id = g.next_id;
            g.next_id += 1;
            let entry = LogEntry {
                id,
                timestamp_ms: now.timestamp_millis(),
                time_str: now.format("%H:%M:%S%.3f").to_string(),
                level,
                source: source.into(),
                message: message.into(),
            };
            if g.entries.len() >= g.max_entries {
                g.entries.pop_front();
            }
            g.entries.push_back(entry.clone());
            entry
        };
        let _ = self.tx.send(entry.clone());
        entry
    }

    pub fn info(&self, source: impl Into<String>, message: impl Into<String>) {
        let _ = self.append(LogLevel::Info, source, message);
    }

    pub fn warn(&self, source: impl Into<String>, message: impl Into<String>) {
        let _ = self.append(LogLevel::Warn, source, message);
    }

    pub fn error(&self, source: impl Into<String>, message: impl Into<String>) {
        let _ = self.append(LogLevel::Error, source, message);
    }

    pub fn debug(&self, source: impl Into<String>, message: impl Into<String>) {
        let _ = self.append(LogLevel::Debug, source, message);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<LogEntry> {
        self.tx.subscribe()
    }

    pub fn list(&self, source_filter: Option<&str>, level_filter: Option<LogLevel>, query: Option<&str>, limit: usize) -> Vec<LogEntry> {
        let g = self.inner.lock().unwrap();
        let q = query.map(|s| s.to_lowercase());
        g.entries
            .iter()
            .filter(|e| source_filter.map_or(true, |s| s.is_empty() || e.source.eq_ignore_ascii_case(s)))
            .filter(|e| level_filter.map_or(true, |l| e.level == l))
            .filter(|e| {
                q.as_deref().map_or(true, |q| {
                    q.is_empty()
                        || e.message.to_lowercase().contains(q)
                        || e.source.to_lowercase().contains(q)
                })
            })
            .rev()
            .take(limit)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    pub fn clear(&self) {
        let mut g = self.inner.lock().unwrap();
        g.entries.clear();
    }

    /// Export sanitized report text (redacting private keys, tokens, passwords, and bearer headers).
    pub fn export_text(&self, header: &str, sanitize: bool) -> String {
        let mut out = String::new();
        out.push_str(header);
        out.push_str("\n---\n");
        let entries = {
            let g = self.inner.lock().unwrap();
            g.entries.iter().cloned().collect::<Vec<_>>()
        };
        for e in entries {
            let msg = if sanitize {
                sanitize_log_line(&e.message)
            } else {
                e.message
            };
            out.push_str(&format!(
                "[{}] [{:?}] [{}] {}\n",
                e.time_str, e.level, e.source, msg
            ));
        }
        out
    }
}

pub fn sanitize_log_line(line: &str) -> String {
    let mut s = line.to_string();
    for key in ["password=", "token=", "authorization:", "private_key=", "secret=", "uuid="] {
        let lower = s.to_lowercase();
        if let Some(idx) = lower.find(key) {
            let start = idx + key.len();
            let end = s[start..]
                .find(|c: char| c.is_whitespace() || c == '&' || c == ';' || c == ',' || c == '"')
                .map(|off| start + off)
                .unwrap_or(s.len());
            if end > start {
                s.replace_range(start..end, "[REDACTED]");
            }
        }
    }
    s
}

/// Brand naming helper mirroring `BrandText.kt`.
pub const BRAND_EN: &str = "Blackdey";
pub const BRAND_FA: &str = "بلک دی";
pub const APP_VERSION: &str = "1.0.5";
pub const APP_VERSION_CODE: u32 = 9;
pub const REPO_SLUG: &str = "luciferee6ih/blackdey";
pub const TELEGRAM_CHANNEL: &str = "https://t.me/theacproject";
pub const TELEGRAM_GROUP: &str = "https://t.me/theacprojectgp";
