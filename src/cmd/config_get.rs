#[derive(Debug)]
#[derive(Clone)]
pub struct ConfigGet {
    setting: String
}

impl ConfigGet {
    pub fn new(setting: String) -> ConfigGet {
        ConfigGet {
            setting
        }
    }

    pub fn setting(&self) -> &str {
        &self.setting
    }

    pub fn build_response(&self, value: String) -> String {
        let setting = self.setting();
        format!("*2\r\n${}\r\n{}\r\n${}\r\n{}\r\n", setting.len(), setting, value.len(), value)
    }

}