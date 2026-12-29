use abp_node::{
    client::socks5_forward_socket, ensure_loopback_listener, resolve_socket_addr, tls, token_digest,
};
use anyhow::{Context, Result};
use std::{env, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{net::TcpListener, sync::Semaphore, time::timeout};
use zeroize::Zeroizing;

const MAX_LOCAL_CONNECTIONS: usize = 128;

fn option(args: &[String], name: &str) -> Result<String> {
    let index = args
        .iter()
        .position(|value| value == name)
        .ok_or_else(|| anyhow::anyhow!("missing required option {name}"))?;
    args.get(index + 1)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("missing value for {name}"))
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args
        .iter()
        .any(|value| value == "--version" || value == "-V")
    {
        println!("abp-socks {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|value| value == "--help" || value == "-h") {
        println!(
            "Usage: abp-socks --local 127.0.0.1:1080 --addr vpn.example.com:8443 --server-name vpn.example.com --ca trusted-ca.pem"
        );
        println!("Required environment: ABP_TOKEN.");
        println!(
            "SOCKS5 CONNECT and UDP ASSOCIATE are supported; destinations must be allowlisted by the server."
        );
        return Ok(());
    }

    let local: SocketAddr = option(&args, "--local")?
        .parse()
        .context("invalid local SOCKS5 listen address")?;
    ensure_loopback_listener(local, "ABP SOCKS5 listener")?;
    let server_address = resolve_socket_addr(&option(&args, "--addr")?)
        .await
        .context("invalid or unresolvable ABP server address")?;
    let server_name = option(&args, "--server-name")?;
    let ca = option(&args, "--ca")?;
    let token = Zeroizing::new(
        env::var("ABP_TOKEN").context("ABP_TOKEN environment variable is required")?,
    );
    token_digest(token.as_bytes()).context("validating ABP_TOKEN")?;
    let token = Arc::new(token);
    let client_config = tls::load_client_config(ca)?;

    let listener = TcpListener::bind(local)
        .await
        .with_context(|| format!("binding local SOCKS5 listener on {local}"))?;
    let actual = listener.local_addr()?;
    println!("ABP SOCKS5 listener on {actual}");
    println!("ABP server: {server_address}; server name: {server_name}");
    println!("Bind to loopback (127.0.0.1) unless a separate access-control layer is configured.");

    let permits = Arc::new(Semaphore::new(MAX_LOCAL_CONNECTIONS));
    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            signal = &mut shutdown => {
                signal.context("waiting for shutdown signal")?;
                println!("shutdown requested; stopping SOCKS5 listener");
                break;
            }
            accepted = listener.accept() => {
                let (local_socket, peer) = accepted.context("accepting local SOCKS5 connection")?;
                let permit = match permits.clone().try_acquire_owned() {
                    Ok(permit) => permit,
                    Err(_) => {
                        eprintln!("SOCKS5 connection limit reached; rejected {peer}");
                        drop(local_socket);
                        continue;
                    }
                };
                let token = token.clone();
                let config = client_config.clone();
                let server_name = server_name.clone();
                tokio::spawn(async move {
                    let result = timeout(
                        Duration::from_secs(24 * 60 * 60),
                        socks5_forward_socket(
                            local_socket,
                            server_address,
                            &server_name,
                            config,
                            token,
                        ),
                    )
                    .await
                    .context("SOCKS5 session exceeded 24-hour limit")
                    .and_then(|value| value);
                    if let Err(error) = result {
                        eprintln!("SOCKS5 connection for {peer} closed: {error:#}");
                    }
                    drop(permit);
                });
            }
        }
    }
    Ok(())
}
