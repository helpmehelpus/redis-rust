#[derive(Debug)]
pub struct PSync {
}

impl PSync {
    pub fn new() -> Self {
        PSync {}
    }

    pub fn build_response(self) -> String {
        "+FULLRESYNC <REPL_ID> 0\r\n".to_string()
    }
}