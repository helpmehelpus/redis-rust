use bytes;
use std::{io, str};
use bytes::{Buf, BytesMut};
use crate::cmd::{Ping, Echo, Cmd, ConfigGet, Set, Get, Keys, Info, ReplConf, PSync};
use crate::result::Result;

pub enum Resp {
    SimpleString(String),
    BulkString(Vec<u8>),
    Array(Vec<Resp>),
    Error(String),
}

fn parse_line(buf: &mut BytesMut) -> Option<BytesMut> {
    if let Some(pos) = buf.windows(2).position(|w| w == b"\r\n") {
        let mut line = buf.split_to(pos + 2);
        line.truncate(line.len() - 2); // remove CRLF
        Some(line)
    } else {
        None
    }
}

pub fn parse_resp(buf: &mut BytesMut) -> Option<Resp> {
    if buf.is_empty() {
        return None;
    }

    match buf[0] {
        b'+' => {
            let line= parse_line(buf)?;
            let simple_string = str::from_utf8(&line[1..]).ok()?;
            Some(Resp::SimpleString(simple_string.to_string()))
        },
        b'$' => {
            let line = parse_line(buf)?;
            let len = str::from_utf8(&line[1..]).ok()?.parse::<usize>().ok()?;
            if buf.len() < len + 2 {
                return None;
            }

            let data = buf.split_to(len);
            buf.advance(2); // skip \r\n\
            Some(Resp::BulkString(data.to_vec()))
        },
        b'*' => {
            let line = parse_line(buf)?;
            let count: usize = std::str::from_utf8(&line[1..]).ok()?.parse().ok()?;
            let mut items = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(parse_resp(buf)?);
            }
            Some(Resp::Array(items))
        }
        _ => Some(Resp::Error(format!("unexpected response byte: {:?}", buf[0]))),
    }
}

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
        "psync" => Cmd::PSync(PSync::new()),
        _ => panic!("unknown command")
    };
    Ok(command)
}