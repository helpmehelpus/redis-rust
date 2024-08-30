// use std::time::Duration;
use bytes::Bytes;

#[derive(Debug)]
pub struct Set {
    key: String,
    value: Bytes,
    // expire: Option<Duration>
}

impl Set {
    pub fn new(key: impl ToString, value: &str) -> Set {
        Set {
            key: key.to_string(),
            value: Bytes::copy_from_slice(value.as_bytes())
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn value(&self) -> &Bytes {
        &self.value
    }

    pub fn build_response(self) -> String {
        "+OK\r\n".to_string()
    }
}
