use std::{
    io::{BufRead, BufReader},
    net::{SocketAddr, TcpListener},
};

fn main() {
    let addr: SocketAddr = ([127, 0, 0, 1], 8001).into();
    let listener = TcpListener::bind(addr).unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        let mut buf_reader = BufReader::new(&stream);
        loop {
            let mut line = String::new();
            match buf_reader.read_line(&mut line) {
                Ok(bytes) => {
                    if bytes > 0 {
                        let len = line.bytes().len();
                        println!("{line} - and is {len} bytes long");
                        if line.as_bytes().eq(b"bye\n") {
                            println!("Thank you for today!");
                            stream
                                .shutdown(std::net::Shutdown::Both)
                                .expect("shutdown failed");
                            break;
                        }
                    }
                }
                Err(_) => panic!("couldn't read"),
            }
        }
    }
}
