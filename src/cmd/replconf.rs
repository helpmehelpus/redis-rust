#[derive(Debug, Clone)]
pub struct ReplConf {
}

impl ReplConf {
    pub fn new() -> Self {
        ReplConf {}
    }

    pub fn build_response(self) -> String {
        "+OK\r\n".to_string()
    }
}