#[derive(Debug)]
pub struct Keys {
    pattern: String,
}

impl Keys {
    pub fn new(pattern: &str) -> Keys {
        Keys {
            pattern: pattern.to_string()
        }
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    pub fn build_response(&self, key: String) -> String {
        format!("*1\r\n${}\r\n{}\r\n", key.len(), key)
    }
}