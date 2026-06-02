use crate::common::NodeId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaultConfig {
    pub drop_rate: f32,
    pub delay_ms: u64,
    pub partition: Vec<NodeId>,
}

impl FaultConfig {
    pub fn none() -> Self {
        Self {
            drop_rate: 0.0,
            delay_ms: 0,
            partition: Vec::new(),
        }
    }
}
