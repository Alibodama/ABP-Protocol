//! Loopback-only HTTP status listener.
//!
//! This is a diagnostics endpoint, not a control plane. It serves counters and
//! rejects every method other than GET, and every path other than `/status`
//! and `/health`.

use crate::stats::SessionStats;
use anyhow::{bail, Context, Result};
use std::{
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};

const READ_LIMIT: usize = 2048;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

pub fn ensure_loopback_status(address: SocketAddr) -> Result<()> {
    if !address.ip().is_loopback() {
        bail!("status listener must bind to a loopback address");
    }
    Ok(())
}

pub async fn serve(
    listener: TcpListener,
    stats: Arc<SessionStats>,
    started: Instant,
) -> Result<()> {
    let bound = listener
        .local_addr()
        .context("reading status listener address")?;
    ensure_loopback_status(bound)?;
    loop {
        let (socket, _) = listener
            .accept()
            .await
            .context("accepting status connection")?;
        let stats = stats.clone();
        tokio::spawn(async move {
            if let Err(error) = handle_one(socket, stats, started).await {
                eprintln!("ABP status request failed: {error:#}");
            }
        });
    }
}

async fn handle_one(
    mut socket: TcpStream,
    stats: Arc<SessionStats>,
    started: Instant,
) -> Result<()> {
    let mut buffer = [0u8; READ_LIMIT];
    let read = timeout(REQUEST_TIMEOUT, socket.read(&mut buffer))
        .await
        .context("status request timed out")?
        .context("reading status request")?;
    let request = String::from_utf8_lossy(&buffer[..read]);
    let first = request.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    if method != "GET" {
        write_response(&mut socket, 405, b"{\"error\":\"method not allowed\"}").await?;
        return Ok(());
    }
    let body = match path {
        "/health" => "{\"status\":\"ok\"}".to_owned(),
        "/status" => {
            let uptime = started.elapsed().as_secs();
            stats.to_json(uptime)
        }
        _ => {
            write_response(&mut socket, 404, b"{\"error\":\"not found\"}").await?;
            return Ok(());
        }
    };
    write_response(&mut socket, 200, body.as_bytes()).await?;
    Ok(())
}

async fn write_response(socket: &mut TcpStream, status: u16, body: &[u8]) -> Result<()> {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.0 {status} {reason}\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    socket.write_all(header.as_bytes()).await?;
    socket.write_all(body).await?;
    socket.shutdown().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncReadExt;

    async fn read_http(address: SocketAddr, request: &[u8]) -> String {
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(request).await.unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        response
    }

    #[tokio::test]
    async fn status_serves_counters_and_rejects_other_paths() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let stats = SessionStats::shared();
        stats
            .accepted
            .fetch_add(3, std::sync::atomic::Ordering::Relaxed);
        let started = Instant::now();
        tokio::spawn(async move {
            let _ = serve(listener, stats, started).await;
        });

        let health = read_http(address, b"GET /health HTTP/1.0\r\n\r\n").await;
        assert!(health.contains("200"));
        assert!(health.contains("\"status\":\"ok\""));

        let status = read_http(address, b"GET /status HTTP/1.1\r\nHost: localhost\r\n\r\n").await;
        assert!(status.contains("200"));
        assert!(status.contains("\"accepted\":3"));
        assert!(!status.to_ascii_lowercase().contains("token"));

        let missing = read_http(address, b"GET /secrets HTTP/1.0\r\n\r\n").await;
        assert!(missing.contains("404"));

        let posted = read_http(address, b"POST /status HTTP/1.0\r\n\r\n").await;
        assert!(posted.contains("405"));
    }

    #[test]
    fn non_loopback_status_is_rejected() {
        assert!(ensure_loopback_status("127.0.0.1:9090".parse().unwrap()).is_ok());
        assert!(ensure_loopback_status("[::1]:9090".parse().unwrap()).is_ok());
        assert!(ensure_loopback_status("0.0.0.0:9090".parse().unwrap()).is_err());
    }
}
