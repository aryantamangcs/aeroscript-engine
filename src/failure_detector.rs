use crate::common::{NodeId, TimestampMs};
use crate::membership::{MembershipView, PeerStatus};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct FailureDetectorConfig {
    pub suspect_timeout_ms: u64,
    pub dead_timeout_ms: u64,
}

#[derive(Debug)]
pub struct FailureDetector {
    config: FailureDetectorConfig,
    last_heartbeat: HashMap<NodeId, TimestampMs>,
}

impl FailureDetector {
    pub fn new(config: FailureDetectorConfig) -> Self {
        Self {
            config,
            last_heartbeat: HashMap::new(),
        }
    }

    pub fn record_heartbeat(&mut self, node_id: &NodeId, now_ms: TimestampMs) {
        self.last_heartbeat.insert(node_id.clone(), now_ms);
    }

    pub fn evaluate(&mut self, now_ms: TimestampMs, membership: &mut MembershipView) -> Vec<NodeId> {
        let mut changed = Vec::new();
        let local_id = membership.local_id().clone();

        for peer in membership.peers_mut() {
            if peer.id == local_id {
                continue;
            }
            if matches!(peer.status, PeerStatus::Dead | PeerStatus::Left) {
                continue;
            }

            let last_seen = self
                .last_heartbeat
                .get(&peer.id)
                .copied()
                .unwrap_or(peer.last_seen_ms);
            let elapsed = now_ms.saturating_sub(last_seen);
            let next_status = if elapsed >= self.config.dead_timeout_ms {
                PeerStatus::Dead
            } else if elapsed >= self.config.suspect_timeout_ms {
                PeerStatus::Suspect
            } else {
                PeerStatus::Alive
            };

            if peer.status != next_status {
                peer.status = next_status;
                peer.last_seen_ms = now_ms;
                changed.push(peer.id.clone());
            }
        }

        changed
    }
}
