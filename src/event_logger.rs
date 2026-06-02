use crate::common::{NodeId, TimestampMs};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub timestamp_ms: TimestampMs,
    pub node_id: NodeId,
    pub event_type: String,
    pub fields: HashMap<String, String>,
}

#[derive(Debug)]
pub struct EventLogError {
    message: String,
}

impl EventLogError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for EventLogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for EventLogError {}

pub trait EventSink: Send + Sync {
    fn emit(&self, event: &Event) -> Result<(), EventLogError>;
}

#[derive(Debug, Default)]
pub struct JsonStdoutLogger;

impl EventSink for JsonStdoutLogger {
    fn emit(&self, event: &Event) -> Result<(), EventLogError> {
        let line =
            serde_json::to_string(event).map_err(|err| EventLogError::new(err.to_string()))?;
        println!("{line}");
        Ok(())
    }
}
