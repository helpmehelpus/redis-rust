use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct Ping {}

impl Ping {
    pub fn new() -> Self {
        Ping {}
    }

    pub fn build_response(self) -> Bytes {
        Bytes::from_static(b"+PONG\r\n")
    }
}
