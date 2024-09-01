mod parser;
mod error;
mod result;
mod cmd;
mod db;

use std::collections::HashMap;
use std::env;
use std::sync::{Arc, Mutex};
use std::time::{Instant};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use crate::cmd::{Cmd};
use crate::db::DBValue;
use crate::parser::parse_command;

struct Server {
    dir: Option<String>,
    dbfilename: Option<String>,
    kvstore: HashMap<String, DBValue>
}

impl Server {
    fn new(cfg: InitConfig) -> Server {
        Server {
            dir: cfg.dir,
            dbfilename: cfg.dbfilename,
            kvstore: HashMap::new(),
        }
    }
    fn rdb_cfg(&self) -> InitConfig {
        InitConfig {
            dir: self.dir.clone(),
            dbfilename: self.dbfilename.clone()
        }
    }
}

#[derive(Debug)]
struct InitConfig {
    dir: Option<String>,
    dbfilename: Option<String>
}

fn get_init_config(args: &Vec<String>) -> InitConfig {
    match args.get(1) {
        Some(arg) => {
            match arg.as_str() {
                "--dir" => {
                    InitConfig {
                        dir: Some(args[2].clone().to_string()),
                        dbfilename: Some(args[4].clone().to_string())
                    }
                }
                _ => {
                    InitConfig {
                        dir: None,
                        dbfilename: None
                    }
                }
            }
        }
        _ => {
            InitConfig {
                dir: None,
                dbfilename: None
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    let init_config = get_init_config(&args);

    let server = Arc::new(Mutex::new(Server::new(init_config)));

    let listener = TcpListener::bind("127.0.0.1:6379").await
        .expect("Unable to bind to port 6379");

    loop {
        let stream = listener.accept().await;
        let server = server.clone();

        match stream {
            Ok((socket, _)) => {
                println!("accepted new connection");
                tokio::spawn(async move {
                    process(socket, server).await;
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }

    }
}

async fn process(mut socket: TcpStream, db: Arc<Mutex<Server>>) {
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
                db.kvstore.insert(set.key().to_string(), DBValue {
                    value: set.value(),
                    timestamp: Instant::now(),
                    expire: set.expire()
                });
                set.build_response()
            }
            Cmd::Get(get) => {
                let mut db = db.lock().unwrap();
                let value = match db.kvstore.get(get.key()) {
                    Some(v) => {
                        match v.expire {
                            Some(d) => {
                                if Instant::now().duration_since(v.timestamp()) > d {
                                    db.kvstore.remove(get.key());
                                    None
                                } else {
                                    Some(v)
                                }
                            },
                            None => Some(v)
                        }
                    }
                    None => None
                };
                get.build_response(value)
            }
            Cmd::ConfigGet(cfg_get) => {
                let db = db.lock().unwrap();
                let rdb_cfg = db.rdb_cfg();
                let value = match cfg_get.setting() {
                    "dir" => rdb_cfg.dir.unwrap(),
                    _ => rdb_cfg.dbfilename.unwrap()
                };
                cfg_get.build_response(value)
            }
        };

        socket.write(response.as_bytes()).await.unwrap();
    }
}
