#[derive(Debug)]
pub struct Command {
}

impl Command {
    pub fn new() -> Self {
        Command {}
    }

    pub fn build_response(self) -> String {
        "+PONG\r\n".to_string()
    }
}