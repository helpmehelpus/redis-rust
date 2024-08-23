use std::{
    io::{Read, Write},
    net::TcpListener
};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                println!("accepted new connection");

                loop {
                    let mut buf = [0; 512];
                    stream.read(&mut buf).expect("Unable to read from stream");

                    stream.write("+PONG\r\n".as_bytes()).expect("Unable to write to stream");
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
