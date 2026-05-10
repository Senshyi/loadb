use tokio::{io::{AsyncBufReadExt, BufReader}, net::{TcpListener, TcpStream}};

#[tokio::main]
async fn main() {
    let connection = TcpListener::bind("127.0.0.1:2345").await.unwrap();

    loop {
        let (stream, _) = connection.accept().await.unwrap();
        tokio::spawn(handle_connection(stream));
    }
}

async fn handle_connection(stream: TcpStream) {
    let buf = BufReader::new(stream);
    let mut lines = buf.lines();

    while let Some(line) = lines.next_line().await.unwrap() {
        if line.is_empty() {
            break;
        }
        println!("{}", line);
    }

}
