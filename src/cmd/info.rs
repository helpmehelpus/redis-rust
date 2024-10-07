use crate::Server;

#[derive(Debug)]

pub struct Info {
}

impl Info {
    pub fn new() -> Info {
        Self {}
    }

    pub fn build_response(&self, server: &Server) -> String {
        let out = format!("role:{}\r\n", server.role);
        format!("${}\r\n{}\r\n", out.len(), out)
    }
}