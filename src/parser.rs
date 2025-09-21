use std::{io, str};
use crate::cmd::{Ping, Echo, Cmd, ConfigGet, Set, Get, Keys, Info, ReplConf, PSync};
use crate::result::Result;

fn parse_array_len(buf: &[u8]) -> io::Result<Option<usize>> {
    // recursively reuse parse_array
    match parse_array(buf)? {
        Some(slice) => Ok(Some(slice.len())),
        None => Ok(None),
    }
}

pub fn parse_array(buf: &[u8]) -> io::Result<Option<&[u8]>> {
    // Step 1: Find CRLF for the header
    let header_end = match buf.windows(2).position(|w| w == b"\r\n") {
        Some(p) => p,
        None => return Ok(None), // need more bytes
    };

    let count_str = str::from_utf8(&buf[1..header_end])
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UTF-8 in array count"))?;
    let count: isize = count_str.parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid array count"))?;

    if count < -1 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid array count"));
    }

    if count == -1 {
        return Ok(Some(&buf[..header_end + 2]));
    }

    let mut cursor = header_end + 2; // start after *<count>\r\n
    for _ in 0..count {
        if cursor >= buf.len() {
            return Ok(None); // not enough bytes for next element
        }

        // Determine type of element
        let elem_type = buf[cursor];
        let parsed_len = match elem_type {
            // b'+' => parse_simple_string_len(&buf[cursor..])?,
            // b'-' => parse_simple_string_len(&buf[cursor..])?, // simple errors handled same as + for length
            // b':' => parse_simple_string_len(&buf[cursor..])?, // integers are line-based
            // b'$' => parse_bulk_string_len(&buf[cursor..])?,   // returns full length including payload
            b'*' => parse_array_len(&buf[cursor..])?,        // recursive
            _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "unknown element type")),
        };

        if parsed_len == None {
            return Ok(None); // partial element, need more bytes
        }

        cursor += parsed_len.unwrap();
    }

    Ok(Some(&buf[..cursor]))
}

pub fn parse_simple_string<'a>(buf: &'a [u8]) -> io::Result<Option<&'a [u8]>> {
    // Look for CRLF in the buffer
    let pos = match find_crlf(buf) {
        Some(p) => p,
        None => return Ok(None), // not enough bytes yet
    };

    // Check that the frame starts with '+'
    if buf.is_empty() || buf[0] != b'+' {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "expected '+'"));
    }

    // Return the full frame including '+' and CRLF
    Ok(Some(&buf[..pos + 2]))
}

pub fn find_crlf(buf: &[u8]) -> Option<usize> {
    buf.windows(2).position(|w| w == b"\r\n")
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