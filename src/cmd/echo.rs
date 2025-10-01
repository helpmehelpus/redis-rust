#[derive(Debug, Clone)]
pub struct Echo {
    value: String,
}

impl Echo {
    pub fn new(args: &[&[u8]]) -> Echo {
        Echo {
            value: std::str::from_utf8(args[0]).unwrap().to_string(),
        }
    }

    pub fn build_response(self) -> String {
        format!("${}\r\n{}\r\n", self.value.len(), self.value)
    }
}
