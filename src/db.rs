use bytes::Bytes;
use std::time::{Duration, Instant};

pub struct DBValue {
    pub value: Bytes,
    pub timestamp: Instant,
    pub expire: Option<Duration>,
}

impl DBValue {
    pub fn value(&self) -> &Bytes {
        &self.value
    }

    pub fn timestamp(&self) -> Instant {
        self.timestamp
    }
}
