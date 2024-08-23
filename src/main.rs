use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await
        .expect("Unable to bind to port 6379");

    loop {
        // The second item contains the IP and port of the new connection.
        let (socket, _) = listener.accept().await.expect("Unable to accept TCP connection");
        match socket {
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
    loop {
        let mut buf = [0; 4096];
        socket.read(&mut buf).await.unwrap();

        socket.write("+PONG\r\n".as_bytes()).await.unwrap();
    }
}
