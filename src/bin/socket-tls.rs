use std::{error::Error, io, net::SocketAddr, sync::Arc};

use server::{SAMPLE_CERTIFICATE, SAMPLE_PRIVATE_KEY, TLS_TCP_PORT};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};
use tokio_rustls::{
    TlsAcceptor,
    rustls::{
        ServerConfig,
        crypto::ring,
        pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
    },
    server::TlsStream,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let certificates =
        CertificateDer::pem_file_iter(SAMPLE_CERTIFICATE)?.collect::<Result<Vec<_>, _>>()?;
    let key = PrivateKeyDer::from_pem_file(SAMPLE_PRIVATE_KEY)?;
    let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(certificates, key)?;

    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind(("127.0.0.1", TLS_TCP_PORT)).await?;
    println!("[socket-tls] listening on {}", listener.local_addr()?);

    loop {
        let (stream, peer) = listener.accept().await?;
        println!("[socket-tls] {peer} connected");
        let acceptor = acceptor.clone();
        tokio::spawn(async move {
            let result = async {
                let stream = acceptor.accept(stream).await?;
                println!("[socket-tls] {peer} TLS established");
                read_lines(stream, peer).await
            }
            .await;
            if let Err(error) = result {
                eprintln!("[socket-tls] {peer}: {error}");
            }
            println!("[socket-tls] {peer} disconnected");
        });
    }
}

async fn read_lines(stream: TlsStream<TcpStream>, peer: SocketAddr) -> io::Result<()> {
    let mut stream = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        if stream.read_line(&mut line).await? == 0 {
            break;
        }
        println!("[socket-tls] {peer}: {}", line.trim_end());
        if line.trim_end() == "bye" {
            break;
        }
    }
    stream.get_mut().shutdown().await
}
