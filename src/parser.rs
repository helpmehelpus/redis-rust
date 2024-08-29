use std::{str};
use crate::cmd::{Ping, Echo, Cmd, Command};
use crate::result::Result;

pub fn parse_command(input: &[u8]) -> Result<Cmd> {
    let command_list: Vec<&str> = str::from_utf8(input).unwrap()
        .split("\r\n")
        .filter(|s| !str::is_empty(s) && !str::starts_with(s, '*') && !str::starts_with(s, '$'))
        .collect();

    let command_name = command_list[0];
    let command = match command_name.to_lowercase().as_str() {
        "command" => Cmd::Command(Command::new()),
        "ping"  => Cmd::Ping(Ping::new()),
        "echo" => Cmd::Echo(Echo::new(command_list[1])), // Gross, would need actual parsing for production
        // "set" => Command::Set(Set::new(&command_list)),
        // "get" => Command::Get(Get::new(command_list[1])),
        // "info" => Command::Info(Info::new()),
        // "replconf" => Command::ReplConf(ReplConf::new()),
        // "psync" => Command::Psync(Psync::new()),
        _ => panic!("unknown command")
    };
    Ok(command)
}