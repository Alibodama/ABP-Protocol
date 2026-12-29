use abp_node::{client, resolve_socket_addr, tls};
use anyhow::{Context, Result};
use std::env;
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

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args
        .iter()
        .any(|value| value == "--version" || value == "-V")
    {
        println!("abp-client {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|value| value == "--help" || value == "-h") {
        println!("Usage: abp-client --addr 127.0.0.1:8443 --server-name vpn.example.com --ca ca.crt.pem --message 'hello ABP'");
        println!(
            "Required environment: ABP_TOKEN (same high-entropy token configured on the server)."
        );
        return Ok(());
    }

    let address = resolve_socket_addr(&option(&args, "--addr")?)
        .await
        .context("invalid or unresolvable ABP server address")?;
    let server_name = option(&args, "--server-name")?;
    let ca = option(&args, "--ca")?;
    let message = args
        .iter()
        .position(|value| value == "--message")
        .and_then(|index| args.get(index + 1))
        .cloned()
        .unwrap_or_else(|| "ABP secure transport test".to_owned());
    let token = Zeroizing::new(
        env::var("ABP_TOKEN").context("ABP_TOKEN environment variable is required")?,
    );
    let config = tls::load_client_config(ca)?;
    let response = client::exchange(
        address,
        &server_name,
        config,
        token.as_bytes(),
        message.as_bytes(),
    )
    .await?;
    println!("{}", String::from_utf8_lossy(&response));
    Ok(())
}
