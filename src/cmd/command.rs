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
    pub fn build_command(name: &str) -> Cmd {
        match name.to_lowercase().as_str() {
            "ping"  => Cmd::Ping(Ping::new()),
            _ => panic!("unknown command")
        }
    }
}