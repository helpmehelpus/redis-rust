#[derive(Debug, Clone)]
pub struct Echo {
    value: String
}

impl Echo {
    pub fn new(value: &str) -> Echo {
        Echo { value: value.parse().unwrap() }
    }

    pub fn build_response(self) -> String {
        format!("${}\r\n{}\r\n", self.value.len(), self.value)
    }
}