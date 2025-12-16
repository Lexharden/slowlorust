use tokio::net::TcpStream;
use tokio::io::{AsyncWriteExt, AsyncReadExt};
use tokio::time::{timeout, Duration};
use std::sync::Arc;
use std::net::SocketAddr;

use crate::cli::Args;
use crate::stats::Stats;
use crate::http;
use crate::tls;

pub enum Stream {
    Plain(TcpStream),
    Tls(tokio_rustls::client::TlsStream<TcpStream>),
}

impl Stream {
    pub async fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.write_all(buf).await,
            Stream::Tls(s) => s.write_all(buf).await,
        }
    }

    pub async fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush().await,
            Stream::Tls(s) => s.flush().await,
        }
    }

    pub async fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(buf).await,
            Stream::Tls(s) => s.read(buf).await,
        }
    }
}

pub async fn establish_connection(
    agent_id: usize,
    target_addr: SocketAddr,
    args: &Args,
    stats: &Arc<Stats>,
    host: &str,
) -> Result<Stream, Box<dyn std::error::Error + Send + Sync>> {
    let tcp_stream = match timeout(
        Duration::from_secs(args.timeout),
        TcpStream::connect(target_addr)
    ).await {
        Ok(Ok(stream)) => stream,
        Ok(Err(e)) => {
            stats.connections_failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Err(Box::new(e));
        }
        Err(_) => {
            stats.connections_failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return Err("Connection timeout".into());
        }
    };

    stats.connections_established.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

    if args.verbose {
        println!("[Agent {}] Connected to {}", agent_id, target_addr);
    }

    if args.https {
        let connector = tls::create_tls_connector();
        let domain = rustls::pki_types::ServerName::try_from(host.to_string())
            .map_err(|_| "Invalid DNS name")?;

        let tls_stream = connector.connect(domain, tcp_stream).await?;

        if args.verbose {
            println!("[Agent {}] TLS handshake completed", agent_id);
        }

        Ok(Stream::Tls(tls_stream))
    } else {
        Ok(Stream::Plain(tcp_stream))
    }
}

pub async fn send_request(
    agent_id: usize,
    stream: &mut Stream,
    args: &Args,
    stats: &Arc<Stats>,
    host: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let request = http::build_request(args, host);
    let start = std::time::Instant::now();

    match timeout(
        Duration::from_secs(args.timeout),
        stream.write_all(request.as_bytes())
    ).await {
        Ok(Ok(_)) => {
            stream.flush().await?;
            stats.requests_sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

            if args.verbose {
                println!("[Agent {}] Request sent", agent_id);
            }

            // Leer respuesta
            let mut buffer = vec![0u8; 8192];
            match timeout(
                Duration::from_secs(args.timeout),
                stream.read(&mut buffer)
            ).await {
                Ok(Ok(n)) if n > 0 => {
                    let elapsed = start.elapsed();
                    stats.record_latency(elapsed);
                    stats.add_bytes_received(n as u64);

                    if args.verbose {
                        println!("[Agent {}] Received {} bytes in {:.2}ms",
                                 agent_id, n, elapsed.as_secs_f64() * 1000.0);
                    }
                }
                Ok(Ok(_)) => {
                    if args.verbose {
                        println!("[Agent {}] Connection closed by server", agent_id);
                    }
                }
                Ok(Err(e)) => {
                    if args.verbose {
                        eprintln!("[Agent {}] Read error: {}", agent_id, e);
                    }
                }
                Err(_) => {
                    if args.verbose {
                        eprintln!("[Agent {}] Read timeout", agent_id);
                    }
                }
            }

            Ok(())
        }
        Ok(Err(e)) => {
            stats.requests_failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Err(Box::new(e))
        }
        Err(_) => {
            stats.requests_failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Err("Write timeout".into())
        }
    }
}