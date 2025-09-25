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