use bytes::Bytes;
use std::time::Duration;
#[derive(Debug, Clone)]
pub struct Set {
    key: String,
    value: Bytes,
    expire: Option<Duration>,
}

impl Set {
    // Need to process args better. Some are optional
    // and we can't hard wire positions
    pub fn new(args: &[&[u8]]) -> Set {
        let expire = if args.len() > 2 {
            Some(Duration::from_millis(
                std::str::from_utf8(args[3]).unwrap().parse().unwrap(),
            ))
        } else {
            None
        };
        Set {
            key: String::from_utf8_lossy(args[0]).parse().unwrap(),
            value: Bytes::copy_from_slice(args[1]),
            expire,
        }
    }
    pub fn zzzznew_set(
        key: String,
        value: Bytes,
        expire: Option<Duration>,
        duration: Option<String>,
    ) -> Set {
        let expire: Option<Duration> = match expire {
            Some(_) => Some(Duration::from_millis(duration.unwrap().parse().unwrap())),
            None => None,
        };
        Set { key, value, expire }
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

    pub fn build_resp_array(self) -> String {
        format!(
            "*3\r\n$3\r\nSET\r\n${}\r\n{}\r\n${}\r\n{}\r\n",
            self.key.len(),
            self.key,
            self.value.iter().as_slice().len(),
            std::str::from_utf8(&self.value).unwrap()
        )
    }
}
