#[derive(Debug, Clone)]
pub struct Ping {
}

impl Ping {
    pub fn new() -> Self {
        Ping {}
    }

    pub fn build_response(self) -> String {
        "+PONG\r\n".to_string()
    }
}