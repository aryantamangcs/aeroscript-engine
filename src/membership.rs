use crate::common::{NodeAddress, NodeId, TimestampMs};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PeerStatus {
    Alive,
    Suspect,
    Dead,
    Left,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Peer {
    pub id: NodeId,
    pub address: NodeAddress,
    pub status: PeerStatus,
    pub incarnation: u64,
    pub last_seen_ms: TimestampMs,
}

#[derive(Debug)]
pub struct MembershipError {
    message: String,
}

impl MembershipError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for MembershipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for MembershipError {}

#[derive(Debug)]
pub struct MembershipView {
    local_id: NodeId,
    peers: HashMap<NodeId, Peer>,
}

impl MembershipView {
    pub fn new(local_id: NodeId) -> Self {
        Self {
            local_id,
            peers: HashMap::new(),
        }
    }

    pub fn local_id(&self) -> &NodeId {
        &self.local_id
    }

    pub fn upsert(&mut self, incoming: Peer) -> bool {
        match self.peers.get(&incoming.id) {
            Some(existing) if !should_replace(existing, &incoming) => false,
            _ => {
                self.peers.insert(incoming.id.clone(), incoming);
                true
            }
        }
    }

    pub fn update_status(
        &mut self,
        node_id: &NodeId,
        status: PeerStatus,
        now_ms: TimestampMs,
    ) -> Result<(), MembershipError> {
        let peer = self
            .peers
            .get_mut(node_id)
            .ok_or_else(|| MembershipError::new(format!("unknown peer {node_id}")))?;
        peer.status = status;
        peer.last_seen_ms = now_ms;
        Ok(())
    }

    pub fn mark_seen(&mut self, node_id: &NodeId, now_ms: TimestampMs) -> Result<(), MembershipError> {
        let peer = self
            .peers
            .get_mut(node_id)
            .ok_or_else(|| MembershipError::new(format!("unknown peer {node_id}")))?;
        if !matches!(peer.status, PeerStatus::Dead | PeerStatus::Left) {
            peer.status = PeerStatus::Alive;
        }
        peer.last_seen_ms = now_ms;
        Ok(())
    }

    pub fn peers(&self) -> impl Iterator<Item = &Peer> {
        self.peers.values()
    }

    pub fn peers_mut(&mut self) -> impl Iterator<Item = &mut Peer> {
        self.peers.values_mut()
    }

    pub fn alive_peers(&self) -> Vec<&Peer> {
        self.peers
            .values()
            .filter(|peer| peer.status == PeerStatus::Alive)
            .collect()
    }
}

fn should_replace(existing: &Peer, incoming: &Peer) -> bool {
    if incoming.incarnation > existing.incarnation {
        return true;
    }
    if incoming.incarnation < existing.incarnation {
        return false;
    }
    status_rank(&incoming.status) > status_rank(&existing.status)
}

fn status_rank(status: &PeerStatus) -> u8 {
    match status {
        PeerStatus::Alive => 0,
        PeerStatus::Suspect => 1,
        PeerStatus::Dead => 2,
        PeerStatus::Left => 3,
    }
}
