use std::time::Duration;
use bytes::Bytes;

#[derive(Debug)]
pub struct Set {
    key: String,
    value: Bytes,
    expire: Option<Duration>
}

impl Set {
    pub fn new(key: impl ToString, value: &str, ex: Option<&&str>, dur: Option<&&str>) -> Set {
        let expire: Option<Duration> = match ex {
            Some(_) => Some(Duration::from_millis(dur.unwrap().parse().unwrap())),
            None => None
        };
        Set {
            key: key.to_string(),
            value: Bytes::copy_from_slice(value.as_bytes()),
            expire
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn value(&self) -> Bytes {
        self.value.clone()
    }

    pub fn expire(&self) -> Option<Duration> {
        self.expire
    }

    pub fn build_response(self) -> String {
        "+OK\r\n".to_string()
    }
}
