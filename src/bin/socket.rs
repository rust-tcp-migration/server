use std::{
    io::{self, BufRead, BufReader},
    net::{SocketAddr, TcpListener, TcpStream},
};

use server::TCP_PORT;

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", TCP_PORT))?;
    println!("[socket] listening on {}", listener.local_addr()?);

    loop {
        let (stream, peer) = listener.accept()?;
        println!("[socket] {peer} connected");
        if let Err(error) = read_lines(stream, peer) {
            eprintln!("[socket] {peer}: {error}");
        }
        println!("[socket] {peer} disconnected");
    }
}

fn read_lines(stream: TcpStream, peer: SocketAddr) -> io::Result<()> {
    let mut stream = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = stream.read_line(&mut line)?;
        if bytes == 0 {
            return Ok(());
        }
        println!("[socket] {peer}: {} ({bytes} bytes)", line.trim_end());
        if line == "bye\n" {
            return Ok(());
        }
    }
}
