use bytes;
use bytes::{Buf, Bytes, BytesMut};
use std::str;

#[derive(Debug)]
pub enum Resp {
    SimpleString(Bytes),
    BulkString(Bytes),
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
            let line = parse_line(buf)?;
            Some(Resp::SimpleString(Bytes::copy_from_slice(&line[1..])))
        }
        b'$' => {
            let line = parse_line(buf)?;
            let len = str::from_utf8(&line[1..]).ok()?.parse::<usize>().ok()?;
            if buf.len() < len + 2 {
                return None;
            }

            let data = buf.split_to(len);
            buf.advance(2); // skip \r\n\
            Some(Resp::BulkString(Bytes::copy_from_slice(&data)))
        }
        b'*' => {
            let line = parse_line(buf)?;
            let count: usize = str::from_utf8(&line[1..]).ok()?.parse().ok()?;
            let mut items = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(parse_resp(buf)?);
            }
            Some(Resp::Array(items))
        }
        _ => Some(Resp::Error(format!(
            "unexpected response byte: {:?}",
            buf[0]
        ))),
    }
}
