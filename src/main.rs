mod cmd;
mod db;
mod parser;

use crate::cmd::{Cmd, Set};
use crate::db::DBValue;
use crate::parser::{parse_resp, Resp};
use bytes::{Bytes, BytesMut};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, str};
use tokio::sync::mpsc::Sender;
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt, BufReader},
    net::{
        tcp::{OwnedReadHalf, OwnedWriteHalf},
        TcpListener, TcpStream,
    },
    sync::{mpsc, Mutex},
};

enum Event {
    ClientConnection(TcpStream),
    Command(usize, Cmd),
}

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

    async fn init_handshake(&self) -> Option<TcpStream> {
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
                        .write_all(
                            "*3\r\n$8\r\nREPLCONF\r\n$14\r\nlistening-port\r\n$4\r\n6380\r\n"
                                .as_bytes(),
                        )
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
                        .write_all(
                            "*3\r\n$8\r\nREPLCONF\r\n$4\r\ncapa\r\n$6\r\npsync2\r\n".as_bytes(),
                        )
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

                    return Some(stream);
                }
                Err(e) => panic!("Failed to connect to master: {}", e),
            }
        }
        None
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
        Some(arg) => match arg.as_str() {
            "--dir" => InitConfig {
                dir: Some(args[2].clone().to_string()),
                dbfilename: Some(args[4].clone().to_string()),
                port: 6379,
                role: "master".parse().unwrap(),
                master_repl_offset: Some(0),
                master_replid: Some("8371b4fb1155b71f4a04d3e1bc3e18c4a990aeeb".parse().unwrap()),
            },
            _ => InitConfig {
                dir: None,
                dbfilename: None,
                port: args[2].parse().unwrap(),
                role: if args.len() > 3 {
                    "slave".parse().unwrap()
                } else {
                    "master".parse().unwrap()
                },
                master_repl_offset: None,
                master_replid: None,
            },
        },
        _ => InitConfig {
            dir: None,
            dbfilename: None,
            port: 6379,
            role: "master".parse().unwrap(),
            master_repl_offset: Some(0),
            master_replid: Some("8371b4fb1155b71f4a04d3e1bc3e18c4a990aeeb".parse().unwrap()),
        },
    }
}

async fn accept_replication_bytes(mut stream: OwnedReadHalf, tx: Sender<Event>) {
    let mut buf = [0; 256];

    loop {
        // Read whatever is in the stream into buf
        match stream.read(&mut buf).await {
            Ok(0) => {
                break;
            }
            Ok(n) => {
                println!("Stuff in replication stream");
                // frame/parse into resp
                // build command from resp
                let mut buf = BytesMut::from(&buf[..n]);
                while let Some(resp) = parse_resp(&mut buf) {
                    match resp {
                        Resp::SimpleString(s) => {
                            println!("ignoring fullresync response {:?}", s);
                            //
                        }
                        Resp::BulkString(_) => {
                            // let cmd = parse_command(&bulk_string).unwrap();
                        }
                        // How do I make the following pattern matching work to give me my commands?
                        // get the name from the first part, send rest as args
                        Resp::Array(resp) => {
                            if let [Resp::BulkString(cmd), Resp::BulkString(key), Resp::BulkString(val)] =
                                &resp[..]
                            {
                                // need to create Cmd based on cdm.
                                println!("Command is {:?}", cmd);
                                // let cmd: Cmd = Cmd::build_command(cmd);
                                let set_cmd = Cmd::Set(Set::zzzznew_set(
                                    String::from_utf8_lossy(key).parse().unwrap(),
                                    Bytes::copy_from_slice(val),
                                    None,
                                    None,
                                ));
                                if let Err(e) = tx.send(Event::Command(9999, set_cmd.clone())).await
                                {
                                    eprintln!("Error sending command event: {}", e);
                                    break;
                                }
                            }
                        }
                        _ => panic!("not implemented"),
                    }
                }
            }
            Err(e) => {
                eprintln!("Read error on replication connection {}", e);
                break;
            }
        }
    }
}
async fn accept_connections(listener: TcpListener, tx: Sender<Event>) {
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                tx.send(Event::ClientConnection(stream)).await.unwrap();
            }
            Err(e) => eprintln!("Error accepting connection: {e}"),
        }
    }
}

async fn accept_command(id: usize, mut stream: OwnedReadHalf, tx: Sender<Event>) {
    let mut buf = [0; 1024];

    loop {
        match stream.read(&mut buf).await {
            Ok(0) => {
                println!("Connection {} closed", id);
                break;
            }
            Ok(n) => {
                let mut buf = BytesMut::from(&buf[..n]);
                while let Some(resp) = parse_resp(&mut buf) {
                    match resp {
                        Resp::SimpleString(s) => {
                            println!("Command is {:?}", s);
                        }
                        Resp::BulkString(bulk_string) => {
                            println!("Command is {:?}", bulk_string);
                        }
                        Resp::Array(elements) => {
                            if let Some((first, rest)) = elements.split_first() {
                                if let Resp::BulkString(cmd) = first {
                                    let cmd_str =
                                        str::from_utf8(&cmd).unwrap().to_ascii_uppercase();

                                    println!("Command = {}", cmd_str);

                                    let mut args: Vec<&[u8]> = Vec::new();
                                    for elem in rest {
                                        if let Resp::BulkString(arg) = elem {
                                            args.push(&arg);
                                        }
                                    }
                                    if let Some(cmd) = Cmd::build_command(&cmd_str, &args) {
                                        if let Err(e) =
                                            tx.send(Event::Command(id, cmd.clone())).await
                                        {
                                            eprintln!("Error sending MessageReceived event: {}", e);
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                        Resp::Error(e) => eprintln!("Read error on accept command {}", e),
                    }
                }
            }
            Err(e) => {
                eprintln!("Read error on connection {}: {}", id, e);
                break;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    let server = Server::new(get_init_config(&args));
    let addr = format!("127.0.0.1:{}", get_init_config(&args).port);

    let listener = TcpListener::bind(addr)
        .await
        .expect("Unable to bind to port");

    let (tx, mut rx) = mpsc::channel::<Event>(64);
    // let mut connections: HashMap<usize, OwnedWriteHalf> = HashMap::new();
    let connections: Arc<Mutex<HashMap<usize, OwnedWriteHalf>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let mut conn_id: usize = 0;
    let mut replica_ids: HashSet<usize> = HashSet::new();

    let tx_clone = tx.clone();
    tokio::spawn(async move {
        accept_connections(listener, tx_clone).await;
    });

    let tx_clone = tx.clone();

    if let Some(repl_stream) = server.init_handshake().await {
        let (reader, writer) = repl_stream.into_split();
        let mut conns = connections.lock().await;
        conns.insert(9999, writer);
        tokio::spawn(async move {
            // Need to frame the tcp bytes and emit commands
            accept_replication_bytes(reader, tx_clone).await
        });
    }
    let node = Arc::new(Mutex::new(server));

    while let Some(event) = rx.recv().await {
        match event {
            Event::ClientConnection(stream) => {
                println!("New client connection accepted {}", conn_id);
                let (reader, writer) = stream.into_split();
                let mut conns = connections.lock().await;
                conns.insert(conn_id, writer);

                let tx = tx.clone();
                tokio::spawn(async move {
                    accept_command(conn_id, reader, tx).await;
                });

                conn_id += 1;
            }
            Event::Command(id, cmd) => {
                let mut conns = connections.lock().await;
                let writer = conns.get_mut(&id).unwrap();
                match cmd {
                    Cmd::Ping(ping) => {
                        writer.write_all(&ping.build_response()).await.unwrap();
                    }
                    Cmd::Echo(echo) => {
                        writer
                            .write_all(&echo.build_response().as_bytes())
                            .await
                            .unwrap();
                    }
                    Cmd::Set(set) => {
                        let mut db = node.lock().await;
                        println!("replication ids {:?}", replica_ids);
                        println!(
                            "Inserting command {}, value {}",
                            set.key(),
                            String::from_utf8_lossy(&set.value())
                        );
                        db.kvstore.insert(
                            set.key().to_string(),
                            DBValue {
                                value: set.value(),
                                timestamp: Instant::now(),
                                expire: set.expire(),
                            },
                        );
                        // 9999 is the replication id.
                        if id != 9999 {
                            writer
                                .write(set.clone().build_response().as_bytes())
                                .await
                                .unwrap();
                        }

                        println!("Executed set, need to propagate {:?}", set);
                        for id in replica_ids.iter() {
                            println!("Replica id: {}", id);
                            let replica_stream = conns.get_mut(id).unwrap();
                            replica_stream
                                .write_all(set.clone().build_resp_array().as_bytes())
                                .await
                                .unwrap();
                            replica_stream.flush().await.unwrap();
                        }
                    }
                    Cmd::Get(get) => {
                        let mut db = node.lock().await;
                        let rdb_cfg = db.rdb_cfg();
                        if rdb_cfg.dir.is_none() {
                            let value = match db.kvstore.get(get.key()) {
                                Some(v) => match v.expire {
                                    Some(d) => {
                                        if Instant::now().duration_since(v.timestamp()) > d {
                                            db.kvstore.remove(get.key());
                                            None
                                        } else {
                                            Some(v)
                                        }
                                    }
                                    None => Some(v),
                                },
                                None => None,
                            };
                            writer
                                .write(get.build_response(value).as_bytes())
                                .await
                                .unwrap();
                        } else {
                            let dirname = rdb_cfg.dir.unwrap();
                            let dbfilename = rdb_cfg.dbfilename.unwrap();
                            let filepath = Path::new(&dirname).join(&dbfilename);
                            let file = File::open(&filepath).await;
                            match file {
                                Ok(f) => {
                                    let mut reader = BufReader::new(f);
                                    let mut buffer = [0; 4096];
                                    let mut kbuffer = Vec::new();
                                    let mut vbuffer = Vec::new();
                                    let mut xbuffer = Vec::new();

                                    while let Ok(bytes_read) = reader.read(&mut buffer).await {
                                        if bytes_read == 0 {
                                            break;
                                        }

                                        let mut buffer_iter =
                                            buffer.into_iter().skip_while(|&b| b != 0xFB).skip(1);

                                        let table_size = buffer_iter.next().unwrap();
                                        let _expiry_size = buffer_iter.next().unwrap();

                                        for _ in 0..table_size {
                                            if buffer_iter.next().unwrap() == 0xFC {
                                                for _ in 0..8 {
                                                    xbuffer.push(buffer_iter.next().unwrap());
                                                }
                                                let byte_array: [u8; 8] =
                                                    xbuffer.clone().try_into().expect("Rato");
                                                let expire = usize::from_le_bytes(byte_array);

                                                let _data_type = buffer_iter.next().unwrap();

                                                let kdata_size =
                                                    buffer_iter.next().unwrap() as usize;

                                                for _ in 0..kdata_size {
                                                    kbuffer.push(buffer_iter.next().unwrap());
                                                }

                                                let key =
                                                    String::from_utf8(Vec::from(&kbuffer[..]))
                                                        .unwrap()
                                                        .to_string();

                                                let vdata_size =
                                                    buffer_iter.next().unwrap() as usize;
                                                for _ in 0..vdata_size {
                                                    vbuffer.push(buffer_iter.next().unwrap());
                                                }

                                                db.kvstore.insert(
                                                    key,
                                                    DBValue {
                                                        value: Bytes::from(vbuffer.clone()),
                                                        timestamp: Instant::now(),
                                                        expire: Some(Duration::from_millis(
                                                            expire as u64,
                                                        )),
                                                    },
                                                );

                                                xbuffer.clear();
                                                kbuffer.clear();
                                                vbuffer.clear();
                                            } else {
                                                let kdata_size =
                                                    buffer_iter.next().unwrap() as usize;
                                                for _ in 0..kdata_size {
                                                    kbuffer.push(buffer_iter.next().unwrap());
                                                }

                                                let key =
                                                    String::from_utf8(Vec::from(&kbuffer[..]))
                                                        .unwrap()
                                                        .to_string();

                                                let vdata_size =
                                                    buffer_iter.next().unwrap() as usize;
                                                for _ in 0..vdata_size {
                                                    vbuffer.push(buffer_iter.next().unwrap());
                                                }

                                                db.kvstore.insert(
                                                    key,
                                                    DBValue {
                                                        value: Bytes::from(vbuffer.clone()),
                                                        timestamp: Instant::now(),
                                                        expire: None,
                                                    },
                                                );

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
                                Some(v) => match v.expire {
                                    Some(_) => {
                                        let now = SystemTime::now();
                                        let timestamp_system_time = UNIX_EPOCH + v.expire.unwrap();

                                        if now > timestamp_system_time {
                                            db.kvstore.remove(get.key());
                                            None
                                        } else {
                                            Some(v)
                                        }
                                    }
                                    None => Some(v),
                                },
                                None => None,
                            };
                            writer
                                .write(get.build_response(value).as_bytes())
                                .await
                                .unwrap();
                        }
                    }
                    Cmd::ConfigGet(cfg_get) => {
                        let db = node.lock().await;
                        let rdb_cfg = db.rdb_cfg();
                        let value = match cfg_get.setting() {
                            "dir" => rdb_cfg.dir.unwrap(),
                            _ => rdb_cfg.dbfilename.unwrap(),
                        };
                        writer
                            .write(cfg_get.build_response(value).as_bytes())
                            .await
                            .unwrap();
                    }
                    Cmd::Keys(keys) => {
                        let db = node.lock().await;
                        let rdb_cfg = db.rdb_cfg();
                        let dirname = rdb_cfg.dir.unwrap();
                        let dbfilename = rdb_cfg.dbfilename.unwrap();
                        let filepath = Path::new(&dirname).join(&dbfilename);
                        let file = File::open(&filepath).await;

                        let ks = match file {
                            Ok(f) => {
                                let mut reader = BufReader::new(f);
                                let mut buffer = [0; 1024];
                                let mut kbuffer = Vec::new();
                                let mut keys_vec = Vec::new();

                                while let Ok(bytes_read) = reader.read(&mut buffer).await {
                                    if bytes_read == 0 {
                                        break;
                                    }

                                    let mut buffer_iter =
                                        buffer.into_iter().skip_while(|&b| b != 0xFB).skip(1);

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
                                        let key = String::from_utf8(Vec::from(&kbuffer[..]))
                                            .unwrap()
                                            .to_string();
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
                        writer
                            .write(keys.build_response(ks.clone()).as_bytes())
                            .await
                            .unwrap();
                    }
                    Cmd::Info(info) => {
                        let db = node.lock().await;
                        writer
                            .write(info.build_response(&db).as_bytes())
                            .await
                            .unwrap();
                    }
                    Cmd::ReplConf(replconf) => {
                        writer.write_all(&replconf.build_response()).await.unwrap();
                    }
                    Cmd::PSync(psync) => {
                        println!("New psync request {}", id);

                        writer.write_all(&psync.build_fullresync()).await.unwrap();

                        let empty_rdb_hex = "524544495330303131fa0972656469732d76657205372e322e30fa0a72656469732d62697473c040fa056374696d65c26d08bc65fa08757365642d6d656dc2b0c41000fa08616f662d62617365c000fff06e3bfec0ff5aa2";
                        let payload = decode_hex(empty_rdb_hex).unwrap();
                        let len = format!("${}\r\n", empty_rdb_hex.len());

                        writer.write_all(len.as_bytes()).await.unwrap();
                        writer.write_all(&payload).await.unwrap();
                        writer.write_all(&payload).await.unwrap();

                        replica_ids.insert(id);
                        println!("Psync finished {}", id);
                    }
                }
            }
        }
    }
}

fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    if input.len() % 2 != 0 {
        return Err("Hex input length must be even".to_string());
    }

    input
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16).ok_or("Invalid hex")?;
            let low = (pair[1] as char).to_digit(16).ok_or("Invalid hex")?;
            Ok((high << 4 | low) as u8)
        })
        .collect()
}
