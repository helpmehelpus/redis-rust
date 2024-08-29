mod parser;
mod error;
mod result;
mod cmd;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use crate::cmd::{Cmd};
use crate::parser::parse_command;


#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await
        .expect("Unable to bind to port 6379");

    loop {
        let stream = listener.accept().await;
        match stream {
            Ok((socket, _)) => {
                println!("accepted new connection");
                tokio::spawn(async move {
                    process(socket).await;
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }

    }
}

async fn process(mut socket: TcpStream) {
    let mut buf = [0; 4096];

    loop {
        let bytes_read = socket.read(&mut buf).await.unwrap();

        if bytes_read == 0 {
            return;
        }

        let cmd = parse_command(&buf[0..bytes_read]).unwrap();
        let response = build_response(cmd);


        socket.write(response.as_bytes()).await.unwrap();
    }
}

fn build_response(cmd: Cmd) -> String {
    match cmd {
        Cmd::Command(command) => {
            command.build_response()
        }
        Cmd::Ping(ping) => {
            ping.build_response()
        }
        Cmd::Echo(echo) => {
            echo.build_response()
        }
    }
}