use crate::cmd::{ConfigGet, Echo, Get, Info, Keys, PSync, Ping, ReplConf, Set};

#[derive(Debug, Clone)]
pub enum Cmd {
    Ping(Ping),
    Echo(Echo),
    Set(Set),
    Get(Get),
    ConfigGet(ConfigGet),
    Keys(Keys),
    Info(Info),
    ReplConf(ReplConf),
    PSync(PSync),
}

impl Cmd {
    pub fn build_command(name: &str, args: &[&[u8]]) -> Option<Cmd> {
        match name.to_uppercase().as_str() {
            "PING" => Some(Cmd::Ping(Ping::new())),
            "GET" => Some(Cmd::Get(Get::new(args))),
            "REPLCONF" => Some(Cmd::ReplConf(ReplConf::new())),
            "PSYNC" => Some(Cmd::PSync(PSync::new())),
            "SET" => Some(Cmd::Set(Set::new(args))),
            "INFO" => Some(Cmd::Info(Info::new())),
            "KEYS" => Some(Cmd::Keys(Keys::new())),
            "CONFIG" => Some(Cmd::ConfigGet(ConfigGet::new(args))),
            "ECHO" => Some(Cmd::Echo(Echo::new(args))),
            _ => panic!("unknown command"),
        }
    }
}
