use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Default)]
pub struct MetricsRegistry {
    counters: Mutex<HashMap<String, u64>>,
    gauges: Mutex<HashMap<String, f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub counters: HashMap<String, u64>,
    pub gauges: HashMap<String, f64>,
}

impl MetricsRegistry {
    pub fn inc_counter(&self, name: impl Into<String>, by: u64) {
        let mut counters = self
            .counters
            .lock()
            .expect("metrics counters lock poisoned");
        let entry = counters.entry(name.into()).or_insert(0);
        *entry += by;
    }

    pub fn set_gauge(&self, name: impl Into<String>, value: f64) {
        let mut gauges = self
            .gauges
            .lock()
            .expect("metrics gauges lock poisoned");
        gauges.insert(name.into(), value);
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        let counters = self
            .counters
            .lock()
            .expect("metrics counters lock poisoned")
            .clone();
        let gauges = self
            .gauges
            .lock()
            .expect("metrics gauges lock poisoned")
            .clone();

        MetricsSnapshot { counters, gauges }
    }
}
