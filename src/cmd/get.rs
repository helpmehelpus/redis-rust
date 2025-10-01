use crate::db::DBValue;

#[derive(Debug, Clone)]
pub struct Get {
    key: String,
}

impl Get {
    pub fn new(args: &[&[u8]]) -> Get {
        Get {
            // Change to Bytes when ready to refactor the types of kvstore
            key: String::from_utf8_lossy(args[0]).parse().unwrap(),
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn build_response(&self, res: Option<&DBValue>) -> String {
        match res {
            Some(&ref entry) => {
                let response = String::from_utf8(entry.value().clone().to_vec()).unwrap();
                format!("${}\r\n{}\r\n", response.len(), response)
            }
            None => "$-1\r\n".to_string(),
        }
    }
}
