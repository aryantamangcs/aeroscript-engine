use crate::allocator::Allocator;
use crate::common::{HealthState, NodeConfig, NodeState, TimestampMs};
use crate::event_logger::{Event, EventLogError, EventSink};
use crate::failure_detector::{FailureDetector, FailureDetectorConfig};
use crate::gossip::GossipDigest;
use crate::membership::MembershipView;
use crate::metrics::MetricsRegistry;
use crate::search_executor::SearchExecutor;
use std::collections::HashMap;

pub struct DroneNode {
    config: NodeConfig,
    membership: MembershipView,
    failure_detector: FailureDetector,
    allocator: Allocator,
    search: SearchExecutor,
    metrics: MetricsRegistry,
    event_logger: Box<dyn EventSink>,
    gossip_seq: u64,
}

impl DroneNode {
    pub fn new(
        config: NodeConfig,
        allocator: Allocator,
        search: SearchExecutor,
        event_logger: Box<dyn EventSink>,
    ) -> Self {
        let membership = MembershipView::new(config.id.clone());
        let failure_detector = FailureDetector::new(FailureDetectorConfig {
            suspect_timeout_ms: config.suspect_timeout_ms,
            dead_timeout_ms: config.dead_timeout_ms,
        });

        Self {
            config,
            membership,
            failure_detector,
            allocator,
            search,
            metrics: MetricsRegistry::default(),
            event_logger,
            gossip_seq: 0,
        }
    }

    pub fn config(&self) -> &NodeConfig {
        &self.config
    }

    pub fn membership(&self) -> &MembershipView {
        &self.membership
    }

    pub fn metrics(&self) -> &MetricsRegistry {
        &self.metrics
    }

    pub fn tick(&mut self, now_ms: TimestampMs) -> Result<NodeState, EventLogError> {
        let changes = self.failure_detector.evaluate(now_ms, &mut self.membership);
        if !changes.is_empty() {
            let mut fields = HashMap::new();
            fields.insert("changes".to_string(), changes.join(","));
            self.event_logger.emit(&Event {
                timestamp_ms: now_ms,
                node_id: self.config.id.clone(),
                event_type: "failure_detector_update".to_string(),
                fields,
            })?;
        }

        self.metrics.set_gauge("last_tick_ms", now_ms as f64);
        Ok(self.build_state())
    }

    pub fn build_state(&self) -> NodeState {
        NodeState {
            id: self.config.id.clone(),
            position: self.search.position(),
            health: HealthState::Healthy,
            coverage: self.search.coverage_summaries(),
        }
    }

    pub fn apply_gossip(&mut self, digest: GossipDigest) {
        for peer in digest.membership_updates {
            self.membership.upsert(peer);
        }
        self.gossip_seq = self.gossip_seq.saturating_add(1);
    }

    pub fn assignments(&self, nodes: &[crate::common::NodeId]) -> Vec<crate::common::Assignment> {
        self.allocator.assign(nodes)
    }
}
