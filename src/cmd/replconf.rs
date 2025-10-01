use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct ReplConf {
}

impl ReplConf {
    pub fn new() -> Self {
        ReplConf {}
    }

    pub fn build_response(self) -> Bytes {
        Bytes::from_static(b"+OK\r\n")
    }
}