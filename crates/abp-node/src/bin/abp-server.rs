use abp_node::{server, tls, token_digest};
use anyhow::{Context, Result};
use std::{collections::HashSet, env, net::SocketAddr};
use tokio::net::TcpListener;
use zeroize::Zeroizing;

fn option(args: &[String], name: &str) -> Result<String> {
    let index = args
        .iter()
        .position(|value| value == name)
        .ok_or_else(|| anyhow::anyhow!("missing required option {name}"))?;
    args.get(index + 1)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("missing value for {name}"))
}

fn allowed_targets() -> Result<HashSet<SocketAddr>> {
    let raw = env::var("ABP_ALLOWED_TARGETS").unwrap_or_default();
    let mut targets = HashSet::new();
    for item in raw
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
    {
        targets.insert(
            item.parse::<SocketAddr>().with_context(|| {
                format!("invalid literal IP:port in ABP_ALLOWED_TARGETS: {item}")
            })?,
        );
    }
    Ok(targets)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|value| value == "--version" || value == "-V") {
        println!("abp-server {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|value| value == "--help" || value == "-h") {
        println!(
            "Usage: abp-server --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem"
        );
        println!("Required environment: ABP_SERVER_TOKEN or comma-separated ABP_SERVER_TOKENS (each at least 32 random bytes).");
        println!("Optional environment: ABP_ALLOWED_TARGETS=203.0.113.5:443,198.51.100.10:80");
        return Ok(());
    }

    let listen: SocketAddr = option(&args, "--listen")?
        .parse()
        .context("invalid listen address")?;
    let cert = option(&args, "--cert")?;
    let key = option(&args, "--key")?;
    let raw_tokens = env::var("ABP_SERVER_TOKENS")
        .or_else(|_| env::var("ABP_SERVER_TOKEN"))
        .context("ABP_SERVER_TOKEN or ABP_SERVER_TOKENS environment variable is required")?;
    let raw_tokens = Zeroizing::new(raw_tokens);
    let tokens: Vec<Zeroizing<String>> = raw_tokens
        .split(',')
        .map(|value| Zeroizing::new(value.trim().to_owned()))
        .collect();
    if tokens.is_empty()
        || tokens.len() > 256
        || tokens.iter().any(|token| token.is_empty())
    {
        anyhow::bail!("configure between 1 and 256 non-empty comma-separated tokens");
    }
    let token_hashes = tokens
        .iter()
        .map(|token| token_digest(token.as_bytes()))
        .collect::<Result<Vec<_>>>()?;
    let targets = allowed_targets()?;

    let tls_config = tls::load_server_config(cert, key)?;
    let listener = TcpListener::bind(listen)
        .await
        .with_context(|| format!("binding ABP listener on {listen}"))?;
    let actual = listener.local_addr()?;
    println!("ABP/1 TLS 1.3 server listening on {actual}");
    println!("Maximum concurrent connections: 128; per-frame limit: 1 MiB");
    println!("Active bearer credentials: {}", token_hashes.len());
    println!("Authorized TCP forwarding targets: {}", targets.len());

    server::run_with_tokens(listener, tls_config, token_hashes, targets).await?;
    Ok(())
}
