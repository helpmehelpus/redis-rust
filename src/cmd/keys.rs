#[derive(Debug, Clone)]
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

    pub fn build_response(&self, keys: Vec<String>) -> String {
        let mut response = format!("*{}\r\n", keys.len());

        for key in keys {
            let formatted = format!("${}\r\n{}\r\n", key.len(), key);
            response.push_str(&formatted);
        }

        response
    }
}