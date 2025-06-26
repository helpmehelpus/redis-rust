use std::{str};
use crate::cmd::{Ping, Echo, Cmd, ConfigGet, Set, Get, Keys, Info, ReplConf};
use crate::result::Result;

pub fn parse_command(input: &[u8]) -> Result<Cmd> {
    let command_list: Vec<&str> = str::from_utf8(input).unwrap()
        .split("\r\n")
        .filter(|s| !str::is_empty(s) && !str::starts_with(s, '*') && !str::starts_with(s, '$'))
        .collect();

    let command_name = command_list[0];
    let command = match command_name.to_lowercase().as_str() {
        "ping"  => Cmd::Ping(Ping::new()),
        "echo" => Cmd::Echo(Echo::new(command_list[1])),
        "set" => Cmd::Set(Set::new(command_list[1], command_list[2], command_list.get(3), command_list.get(4))),
        "get" => Cmd::Get(Get::new(command_list[1])),
        "config" => Cmd::ConfigGet(ConfigGet::new(command_list[2].parse().unwrap())),
        "keys" => Cmd::Keys(Keys::new(command_list[0])),
        "info" => Cmd::Info(Info::new()),
        "replconf" => Cmd::ReplConf(ReplConf::new()),
        // "psync" => Command::Psync(Psync::new()),
        _ => panic!("unknown command")
    };
    Ok(command)
}