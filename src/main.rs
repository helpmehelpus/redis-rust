mod parser;
mod error;
mod result;
mod cmd;
mod db;

use std::collections::HashMap;
use std::{env, str};
use std::path::Path;
use std::fs::File;
use std::io::{BufReader, Read};
use std::sync::{Arc};
use tokio::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use bytes::Bytes;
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
    kvstore: HashMap<String, DBValue>,
    port: isize,
    role: String,
    master_repl_offset: Option<isize>,
    master_replid: Option<String>,
}

impl Server {
    fn new(cfg: InitConfig) -> Server {
        Server {
            dir: cfg.dir,
            dbfilename: cfg.dbfilename,
            kvstore: HashMap::new(),
            port: cfg.port,
            role: cfg.role,
            master_repl_offset: cfg.master_repl_offset,
            master_replid: cfg.master_replid,
        }
    }
    fn rdb_cfg(&self) -> InitConfig {
        InitConfig {
            dir: self.dir.clone(),
            dbfilename: self.dbfilename.clone(),
            port: self.port,
            role: self.role.clone(),
            master_repl_offset: self.master_repl_offset,
            master_replid: self.master_replid.clone(),
        }
    }

    async fn init_handshake(&self) {
        if &self.role == "slave" {
            match TcpStream::connect("127.0.0.1:6379").await {
                Ok(mut stream) => {
                    let mut buf = [0; 4096];

                    stream
                        .write_all("*1\r\n$4\r\nping\r\n".as_bytes())
                        .await
                        .expect("Failed to ping master");

                    let bytes_read = stream.read(&mut buf).await.unwrap();

                    if bytes_read == 0 {
                        panic!("No response to ping");
                    }

                    let ping_res = str::from_utf8(&buf[..bytes_read]).unwrap();
                    println!("{}", ping_res);
                    if ping_res != "+PONG\r\n" {
                        panic!("Expected +PONG, got {}", ping_res);
                    }

                    stream
                        .write_all("*3\r\n$8\r\nREPLCONF\r\n$14\r\nlistening-port\r\n$4\r\n6380\r\n".as_bytes())
                        .await
                        .expect("Failed to replconf listening-port master");

                    let bytes_read = stream.read(&mut buf).await.unwrap();

                    if bytes_read == 0 {
                        panic!("No response to REPLCONF listening-port");
                    }

                    let replconf_lp_res = str::from_utf8(&buf[..bytes_read]).unwrap();
                    println!("{}", replconf_lp_res);
                    if replconf_lp_res != "+OK\r\n" {
                        panic!("Expected +OK, got {}", replconf_lp_res);
                    }

                    stream
                        .write_all("*3\r\n$8\r\nREPLCONF\r\n$4\r\ncapa\r\n$6\r\npsync2\r\n".as_bytes())
                        .await
                        .expect("Failed to replconf capa master");

                    let bytes_read = stream.read(&mut buf).await.unwrap();

                    if bytes_read == 0 {
                        panic!("No response to REPLCONF capa");
                    }

                    let replconf_capa_res = str::from_utf8(&buf[..bytes_read]).unwrap();
                    println!("{}", replconf_capa_res);
                    if replconf_capa_res != "+OK\r\n" {
                        panic!("Expected +OK, got {}", replconf_capa_res);
                    }

                    stream
                        .write_all("*3\r\n$5\r\nPSYNC\r\n$1\r\n?\r\n$2\r\n-1\r\n".as_bytes())
                        .await
                        .expect("Failed to psync master");

                    // let bytes_read = stream.read(&mut buf).await.unwrap();
                    //
                    // if bytes_read == 0 {
                    //     panic!("No response to psync");
                    // }

                    // let psync_res = str::from_utf8(&buf[..bytes_read]).unwrap();
                    // if psync_res != "+FULLRESYNC <REPL_ID> 0\r\n" {
                    //     panic!("Expected +FULLRESYNC <REPL_ID> 0, got {}", psync_res);
                    // }
                },
                Err(e) => panic!("Failed to connect to master: {}", e),
            }
        }
    }
}

#[derive(Debug)]
struct InitConfig {
    dir: Option<String>,
    dbfilename: Option<String>,
    port: isize,
    role: String,
    master_repl_offset: Option<isize>,
    master_replid: Option<String>,
}

fn get_init_config(args: &Vec<String>) -> InitConfig {
    match args.get(1) {
        Some(arg) => {
            match arg.as_str() {
                "--dir" => {
                    InitConfig {
                        dir: Some(args[2].clone().to_string()),
                        dbfilename: Some(args[4].clone().to_string()),
                        port: 6379,
                        role: "master".parse().unwrap(),
                        master_repl_offset: Some(0),
                        master_replid: Some("8371b4fb1155b71f4a04d3e1bc3e18c4a990aeeb".parse().unwrap())
                    }
                }
                _ => {
                    InitConfig {
                        dir: None,
                        dbfilename: None,
                        port: args[2].parse().unwrap(),
                        role: if args.len() > 3 {
                            "slave".parse().unwrap()
                        } else {
                            "master".parse().unwrap()
                        },
                        master_repl_offset: None,
                        master_replid: None
                    }
                }
            }
        }
        _ => {
            InitConfig {
                dir: None,
                dbfilename: None,
                port: 6379,
                role: "master".parse().unwrap(),
                master_repl_offset: Some(0),
                master_replid: Some("8371b4fb1155b71f4a04d3e1bc3e18c4a990aeeb".parse().unwrap())
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    let server = Server::new(get_init_config(&args));
    server.init_handshake().await;

    let node = Arc::new(Mutex::new(server));

    let addr = format!("127.0.0.1:{}", get_init_config(&args).port);

    let listener = TcpListener::bind(addr).await
        .expect("Unable to bind to port");

    loop {
        let stream = listener.accept().await;
        let node = node.clone();

        match stream {
            Ok((socket, _)) => {
                println!("accepted new connection");
                tokio::spawn(async move {
                    process(socket, node).await;
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    if input.len() % 2 != 0 {
        return Err("Hex input length must be even".to_string());
    }

    input.as_bytes()
        .chunks(2)
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16).ok_or("Invalid hex")?;
            let low = (pair[1] as char).to_digit(16).ok_or("Invalid hex")?;
            Ok((high << 4 | low) as u8)
        })
        .collect()
}

async fn process(mut socket: TcpStream, db: Arc<Mutex<Server>>) {
    let mut buf = [0; 4096];

    loop {
        let bytes_read = socket.read(&mut buf).await.unwrap();

        if bytes_read == 0 {
            return;
        }

        let cmd = parse_command(&buf[0..bytes_read]).unwrap();
        match cmd {
            Cmd::Ping(ping) => {
                socket.write(ping.build_response().as_bytes()).await.unwrap();
            }
            Cmd::Echo(echo) => {
                socket.write(echo.build_response().as_bytes()).await.unwrap();
            }
            Cmd::Set(set) => {
                let mut db = db.lock().await;
                db.kvstore.insert(set.key().to_string(), DBValue {
                    value: set.value(),
                    timestamp: Instant::now(),
                    expire: set.expire()
                });
                socket.write(set.build_response().as_bytes()).await.unwrap();
            }
            Cmd::Get(get) => {
                let mut db = db.lock().await;
                let rdb_cfg = db.rdb_cfg();
                if rdb_cfg.dir.is_none() {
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
                    socket.write(get.build_response(value).as_bytes()).await.unwrap();
                } else {
                    let dirname = rdb_cfg.dir.unwrap();
                    let dbfilename = rdb_cfg.dbfilename.unwrap();
                    let filepath = Path::new(&dirname).join(&dbfilename);
                    let file = File::open(&filepath);
                    match file {
                        Ok(f) => {
                            let mut reader = BufReader::new(f);
                            let mut buffer = [0; 4096];
                            let mut kbuffer = Vec::new();
                            let mut vbuffer = Vec::new();
                            let mut xbuffer = Vec::new();

                            while let Ok(bytes_read) = reader.read(&mut buffer) {
                                if bytes_read == 0 {
                                    break;
                                }

                                let mut buffer_iter = buffer.into_iter().skip_while(|&b| b != 0xFB).skip(1);

                                let table_size = buffer_iter.next().unwrap();
                                let _expiry_size = buffer_iter.next().unwrap();

                                for _ in 0..table_size {
                                    if buffer_iter.next().unwrap() == 0xFC {
                                        for _ in 0..8 {
                                            xbuffer.push(buffer_iter.next().unwrap());
                                        }
                                        let byte_array: [u8; 8] = xbuffer.clone().try_into().expect("Rato");
                                        let expire = usize::from_le_bytes(byte_array);

                                        let _data_type = buffer_iter.next().unwrap();

                                        let kdata_size = buffer_iter.next().unwrap() as usize;

                                        for _ in 0..kdata_size {
                                            kbuffer.push(buffer_iter.next().unwrap());
                                        }

                                        let key = String::from_utf8(Vec::from(&kbuffer[..])).unwrap().to_string();

                                        let vdata_size = buffer_iter.next().unwrap() as usize;
                                        for _ in 0..vdata_size {
                                            vbuffer.push(buffer_iter.next().unwrap());
                                        }

                                        db.kvstore.insert(key, DBValue {
                                            value: Bytes::from(vbuffer.clone()),
                                            timestamp: Instant::now(),
                                            expire: Some(Duration::from_millis(expire as u64))
                                        });

                                        xbuffer.clear();
                                        kbuffer.clear();
                                        vbuffer.clear();
                                    } else {
                                        // let _data_type = buffer_iter.next();

                                        let kdata_size = buffer_iter.next().unwrap() as usize;
                                        for _ in 0..kdata_size {
                                            kbuffer.push(buffer_iter.next().unwrap());
                                        }

                                        let key = String::from_utf8(Vec::from(&kbuffer[..])).unwrap().to_string();

                                        let vdata_size = buffer_iter.next().unwrap() as usize;
                                        for _ in 0..vdata_size {
                                            vbuffer.push(buffer_iter.next().unwrap());
                                        }

                                        db.kvstore.insert(key, DBValue {
                                            value: Bytes::from(vbuffer.clone()),
                                            timestamp: Instant::now(),
                                            expire: None
                                        });

                                        kbuffer.clear();
                                        vbuffer.clear();
                                    }
                                }
                            }
                        }
                        Err(_) => {
                            println!("No file available");
                        }
                    };
                    let value = match db.kvstore.get(get.key()) {
                        Some(v) => {
                            match v.expire {
                                Some(_) => {
                                    let now = SystemTime::now();
                                    let timestamp_system_time = UNIX_EPOCH + v.expire.unwrap();

                                    if now > timestamp_system_time {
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
                    socket.write(get.build_response(value).as_bytes()).await.unwrap();
                }
            }
            Cmd::ConfigGet(cfg_get) => {
                let db = db.lock().await;
                let rdb_cfg = db.rdb_cfg();
                let value = match cfg_get.setting() {
                    "dir" => rdb_cfg.dir.unwrap(),
                    _ => rdb_cfg.dbfilename.unwrap()
                };
                socket.write(cfg_get.build_response(value).as_bytes()).await.unwrap();
            }
            Cmd::Keys(keys) => {
                let db = db.lock().await;
                let rdb_cfg = db.rdb_cfg();
                let dirname = rdb_cfg.dir.unwrap();
                let dbfilename = rdb_cfg.dbfilename.unwrap();
                let filepath = Path::new(&dirname).join(&dbfilename);
                let file = File::open(&filepath);

                let ks = match file {
                    Ok(f) => {
                        let mut reader = BufReader::new(f);
                        let mut buffer = [0; 1024];
                        let mut kbuffer = Vec::new();
                        let mut keys_vec = Vec::new();

                        while let Ok(bytes_read) = reader.read(&mut buffer) {
                            if bytes_read == 0 {
                                break;
                            }

                            let mut buffer_iter = buffer.into_iter().skip_while(|&b| b != 0xFB).skip(1);

                            let table_size = buffer_iter.next().unwrap();
                            let _expiry_size = buffer_iter.next();

                            for _ in 0..table_size {
                                let _data_type = buffer_iter.next();
                                let data_size = buffer_iter.next().unwrap() as usize;
                                for _ in 0..data_size {
                                    kbuffer.push(buffer_iter.next().unwrap());
                                }
                                let vsize = buffer_iter.next().unwrap();
                                buffer_iter.nth(vsize as usize - 1);
                                let key = String::from_utf8(Vec::from(&kbuffer[..])).unwrap().to_string();
                                keys_vec.push(key);
                                kbuffer.clear();
                            }
                        }
                        keys_vec.clone()
                    }
                    Err(_) => {
                        println!("No file available");
                        Vec::new()
                    }
                };
                socket.write(keys.build_response(ks.clone()).as_bytes()).await.unwrap();
            },
            Cmd::Info(info) => {
                let db = db.lock().await;
                socket.write(info.build_response(&db).as_bytes()).await.unwrap();
            },
            Cmd::ReplConf(replconf) => {
                socket.write(replconf.build_response().as_bytes()).await.unwrap();
            },
            Cmd::PSync(psync) => {
                socket.write(psync.build_response().as_bytes()).await.unwrap();
                let empty_rdb_hex = "524544495330303131fa0972656469732d76657205372e322e30fa0a72656469732d62697473c040fa056374696d65c26d08bc65fa08757365642d6d656dc2b0c41000fa08616f662d62617365c000fff06e3bfec0ff5aa2";
                let len = format!("${}\r\n", empty_rdb_hex.len());
                socket.write(len.as_bytes()).await.unwrap();
                socket.write(decode_hex(empty_rdb_hex).unwrap().as_slice()).await.unwrap();
                socket.write(decode_hex(empty_rdb_hex).unwrap().as_slice()).await.unwrap();
            }
        };
    }
}
