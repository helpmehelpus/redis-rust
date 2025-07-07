use crate::Server;

#[derive(Debug, Clone)]

pub struct Info {
}

impl Info {
    pub fn new() -> Info {
        Self {}
    }

    pub fn build_response(&self, server: &Server) -> String {
        let out = match server.role.as_str() {
            "master" => format!("role:{}\r\nmaster_replid:{}\r\nmaster_repl_offset:{}\r\n", &server.role, &server.master_replid.as_ref().unwrap(), &server.master_repl_offset.as_ref().unwrap()),
            _ => format!("role:{}\r\n", &server.role)
        };
        format!("${}\r\n{}\r\n", out.len(), out)
    }
}