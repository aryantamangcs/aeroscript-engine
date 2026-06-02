use crate::common::{Assignment, NodeState};
use crate::membership::Peer;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GossipDigest {
    pub from_id: String,
    pub seq: u64,
    pub membership_updates: Vec<Peer>,
    pub node_states: Vec<NodeState>,
    pub assignments: Vec<Assignment>,
}

impl GossipDigest {
    pub fn empty(from_id: impl Into<String>) -> Self {
        Self {
            from_id: from_id.into(),
            seq: 0,
            membership_updates: Vec::new(),
            node_states: Vec::new(),
            assignments: Vec::new(),
        }
    }
}
