#[derive(Debug, Clone)]
pub struct ConfigGet {
    setting: String,
}

impl ConfigGet {
    pub fn new(args: &[&[u8]]) -> ConfigGet {
        ConfigGet {
            setting: String::from_utf8_lossy(args[1]).parse().unwrap(),
        }
    }

    pub fn setting(&self) -> &str {
        &self.setting
    }

    pub fn build_response(&self, value: String) -> String {
        let setting = self.setting();
        format!(
            "*2\r\n${}\r\n{}\r\n${}\r\n{}\r\n",
            setting.len(),
            setting,
            value.len(),
            value
        )
    }
}
