//! Process-local session counters for operational diagnostics.
//!
//! Snapshots contain counters only. They never include tokens, keys, certificate
//! material, peer payloads, or destination allowlists.

use abp_wire::MessageType;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Debug, Default)]
pub struct SessionStats {
    pub accepted: AtomicU64,
    pub rejected_limit: AtomicU64,
    pub auth_failures: AtomicU64,
    pub authenticated: AtomicU64,
    pub active: AtomicU64,
    pub frames_in: AtomicU64,
    pub frames_out: AtomicU64,
    pub payload_bytes_in: AtomicU64,
    pub payload_bytes_out: AtomicU64,
}

impl SessionStats {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn record_in(&self, message_type: MessageType, payload_len: usize) {
        self.frames_in.fetch_add(1, Ordering::Relaxed);
        if message_type == MessageType::Data {
            self.payload_bytes_in
                .fetch_add(payload_len as u64, Ordering::Relaxed);
        }
    }

    pub fn record_out(&self, message_type: MessageType, payload_len: usize) {
        self.frames_out.fetch_add(1, Ordering::Relaxed);
        if message_type == MessageType::Data {
            self.payload_bytes_out
                .fetch_add(payload_len as u64, Ordering::Relaxed);
        }
    }

    /// JSON object of numeric counters. Safe to expose on a loopback status port.
    pub fn to_json(&self, uptime_secs: u64) -> String {
        let load = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
        format!(
            concat!(
                "{{\"protocol\":\"ABP/1\",\"component\":\"abp-server\",",
                "\"uptime_secs\":{},\"accepted\":{},\"rejected_limit\":{},",
                "\"auth_failures\":{},\"authenticated_sessions\":{},",
                "\"active_sessions\":{},\"frames_in\":{},\"frames_out\":{},",
                "\"payload_bytes_in\":{},\"payload_bytes_out\":{}}}"
            ),
            uptime_secs,
            load(&self.accepted),
            load(&self.rejected_limit),
            load(&self.auth_failures),
            load(&self.authenticated),
            load(&self.active),
            load(&self.frames_in),
            load(&self.frames_out),
            load(&self.payload_bytes_in),
            load(&self.payload_bytes_out),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_counts_data_bytes_and_omits_secrets() {
        let stats = SessionStats::shared();
        stats.record_in(MessageType::Auth, 32);
        stats.record_in(MessageType::Data, 11);
        stats.record_out(MessageType::Data, 11);
        stats.authenticated.fetch_add(1, Ordering::Relaxed);
        let json = stats.to_json(4);
        assert!(json.contains("\"uptime_secs\":4"));
        assert!(json.contains("\"frames_in\":2"));
        assert!(json.contains("\"payload_bytes_in\":11"));
        assert!(json.contains("\"payload_bytes_out\":11"));
        assert!(!json.to_ascii_lowercase().contains("token"));
        assert!(!json.contains("secret"));
    }
}
