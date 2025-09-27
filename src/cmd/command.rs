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

// impl Cmd {
//     /// Parses a command name and arguments to produce a Cmd enum.
//     pub fn build_command(name: &str, args: &[&[u8]]) -> Option<Self> {
//         match name.to_ascii_lowercase().as_str() {
//             "ping" => Some(Cmd::Ping(Ping::new(args))),
//             "echo" => Some(Cmd::Echo(Echo::new(args))),
//             "set" => Some(Cmd::Set(Set::new(args))),
//             "get" => Some(Cmd::Get(Get::new(args))),
//             "configget" => Some(Cmd::ConfigGet(ConfigGet::new(args))),
//             "keys" => Some(Cmd::Keys(Keys::new(args))),
//             "info" => Some(Cmd::Info(Info::new(args))),
//             "replconf" => Some(Cmd::ReplConf(ReplConf::new(args))),
//             "psync" => Some(Cmd::PSync(PSync::new(args))),
//             _ => None,
//         }
//     }
// }