use crate::common::{Assignment, NodeId, Sector, SectorId};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Allocator {
    sectors: Vec<Sector>,
}

impl Allocator {
    pub fn new(sectors: Vec<Sector>) -> Self {
        Self { sectors }
    }

    pub fn assign(&self, nodes: &[NodeId]) -> Vec<Assignment> {
        if nodes.is_empty() {
            return Vec::new();
        }

        let mut assignments: HashMap<NodeId, Vec<SectorId>> = nodes
            .iter()
            .cloned()
            .map(|node_id| (node_id, Vec::new()))
            .collect();

        for sector in &self.sectors {
            let mut best_node = &nodes[0];
            let mut best_score = rendezvous_score(best_node, &sector.id);

            for node_id in nodes.iter().skip(1) {
                let score = rendezvous_score(node_id, &sector.id);
                if score > best_score {
                    best_score = score;
                    best_node = node_id;
                }
            }

            if let Some(entry) = assignments.get_mut(best_node) {
                entry.push(sector.id.clone());
            }
        }

        assignments
            .into_iter()
            .map(|(node_id, sector_ids)| Assignment { node_id, sector_ids })
            .collect()
    }
}

fn rendezvous_score(node_id: &str, sector_id: &str) -> u64 {
    let mut data = String::with_capacity(node_id.len() + sector_id.len() + 1);
    data.push_str(node_id);
    data.push('|');
    data.push_str(sector_id);
    fnv1a_64(data.as_bytes())
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf29ce484222325;
    const PRIME: u64 = 0x100000001b3;

    let mut hash = OFFSET;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}
