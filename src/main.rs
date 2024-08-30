mod parser;
mod error;
mod result;
mod cmd;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use bytes::Bytes;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use crate::cmd::{Cmd};
use crate::parser::parse_command;


type KVStore = Arc<Mutex<HashMap<String, Bytes>>>;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await
        .expect("Unable to bind to port 6379");

    let kvstore = Arc::new(Mutex::new(HashMap::new()));

    loop {
        let stream = listener.accept().await;
        let store = kvstore.clone();

        match stream {
            Ok((socket, _)) => {
                println!("accepted new connection");
                tokio::spawn(async move {
                    process(socket, store).await;
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }

    }
}

async fn process(mut socket: TcpStream, db: KVStore) {
    let mut buf = [0; 4096];

    loop {
        let bytes_read = socket.read(&mut buf).await.unwrap();

        if bytes_read == 0 {
            return;
        }

        let cmd = parse_command(&buf[0..bytes_read]).unwrap();
        let response = match cmd {
            Cmd::Ping(ping) => {
                ping.build_response()
            }
            Cmd::Echo(echo) => {
                echo.build_response()
            }
            Cmd::Set(set) => {
                let mut db = db.lock().unwrap();
                db.insert(set.key().to_string(), set.value().clone());
                set.build_response()
            }
            Cmd::Get(get) => {
                let db = db.lock().unwrap();
                let value = db.get(get.key());
                get.build_response(value)
            }
        };

        socket.write(response.as_bytes()).await.unwrap();
    }
}
