#[derive(Debug)]

pub struct Info {
}

impl Info {
    pub fn new() -> Info {
        Self {}
    }

    pub fn build_response(&self, role: &String) -> String {
        let out = format!("role:{}\r\n", role);
        format!("${}\r\n{}\r\n", out.len(), out)
    }
}