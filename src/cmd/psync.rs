use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct PSync {
}

impl PSync {
    pub fn new() -> Self {
        PSync {}
    }

    pub fn build_fullresync(self) -> Bytes {
        Bytes::from_static(b"+FULLRESYNC 8371b4fb1155b71f4a04d3e1bc3e18c4a990aeeb 0\r\n")
    }
}