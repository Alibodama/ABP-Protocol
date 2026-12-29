use abp_config::{parse_config, NodeConfig};
use abp_node::{server, stats::SessionStats, status, tls, token_digest};
use anyhow::{bail, Context, Result};
use std::{collections::HashSet, env, fs, net::SocketAddr, sync::Arc, time::Instant};
use tokio::net::TcpListener;
use zeroize::Zeroizing;

fn parse_tokens(raw_tokens: &str) -> Result<Vec<Zeroizing<String>>> {
    let tokens: Vec<Zeroizing<String>> = raw_tokens
        .split(',')
        .map(|value| Zeroizing::new(value.trim().to_owned()))
        .collect();
    if tokens.is_empty()
        || tokens.len() > 256
        || tokens
            .iter()
            .any(|token| token.len() < 32 || token.len() > 512)
    {
        bail!("configure between 1 and 256 comma-separated tokens, each 32-512 bytes");
    }
    Ok(tokens)
}

fn option(args: &[String], name: &str) -> Result<Option<String>> {
    let Some(index) = args.iter().position(|value| value == name) else {
        return Ok(None);
    };
    args.get(index + 1)
        .cloned()
        .map(Some)
        .ok_or_else(|| anyhow::anyhow!("missing value for {name}"))
}

fn targets_from_env() -> Result<Option<HashSet<SocketAddr>>> {
    let Ok(raw) = env::var("ABP_ALLOWED_TARGETS") else {
        return Ok(None);
    };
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
    Ok(Some(targets))
}

struct Launch {
    listen: SocketAddr,
    cert: String,
    key: String,
    max_connections: usize,
    targets: HashSet<SocketAddr>,
    status_listen: Option<SocketAddr>,
}

fn launch_from_args(args: &[String]) -> Result<Launch> {
    let config_path = option(args, "--config")?;
    let file_config = if let Some(path) = config_path {
        let document = fs::read_to_string(&path)
            .with_context(|| format!("reading configuration file {path}"))?;
        match parse_config(&document).map_err(|error| anyhow::anyhow!(error))? {
            NodeConfig::Server(config) => Some(config),
            NodeConfig::Client(_) => bail!("abp-server requires role = \"server\""),
        }
    } else {
        None
    };

    let listen_flag = option(args, "--listen")?;
    let cert_flag = option(args, "--cert")?;
    let key_flag = option(args, "--key")?;
    let status_flag = option(args, "--status")?;

    let (listen, cert, key, max_connections, file_targets, file_status) =
        if let Some(config) = file_config {
            (
                config.listen,
                config.cert,
                config.key,
                config.max_connections,
                config.allowed_targets,
                config.status_listen,
            )
        } else {
            (
                listen_flag
                    .clone()
                    .context("missing required option --listen")?
                    .parse()
                    .context("invalid listen address")?,
                cert_flag
                    .clone()
                    .context("missing required option --cert")?,
                key_flag.clone().context("missing required option --key")?,
                128,
                Vec::new(),
                None,
            )
        };

    let listen = match listen_flag {
        Some(value) => value.parse().context("invalid listen address")?,
        None => listen,
    };
    let cert = cert_flag.unwrap_or(cert);
    let key = key_flag.unwrap_or(key);
    let status_listen = match status_flag {
        Some(value) => {
            let address: SocketAddr = value.parse().context("invalid status address")?;
            status::ensure_loopback_status(address)?;
            Some(address)
        }
        None => file_status,
    };
    let targets = match targets_from_env()? {
        Some(targets) => targets,
        None => file_targets.into_iter().collect(),
    };
    Ok(Launch {
        listen,
        cert,
        key,
        max_connections,
        targets,
        status_listen,
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args
        .iter()
        .any(|value| value == "--version" || value == "-V")
    {
        println!("abp-server {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|value| value == "--help" || value == "-h") {
        println!(
            "Usage: abp-server --listen 0.0.0.0:8443 --cert server.crt.pem --key server.key.pem"
        );
        println!("       abp-server --config server.toml");
        println!("Required environment: ABP_SERVER_TOKENS (1-256 comma-separated tokens) or legacy ABP_SERVER_TOKEN; each token must contain 32-512 bytes.");
        println!("Optional environment: ABP_ALLOWED_TARGETS=203.0.113.5:443,198.51.100.10:80");
        println!("Optional flag: --status 127.0.0.1:9090 (loopback diagnostics only).");
        println!("Do not put the bearer token in the configuration file.");
        return Ok(());
    }

    let launch = launch_from_args(&args)?;
    let raw_tokens = env::var("ABP_SERVER_TOKENS")
        .or_else(|_| env::var("ABP_SERVER_TOKEN"))
        .context("ABP_SERVER_TOKENS or ABP_SERVER_TOKEN environment variable is required")?;
    let raw_tokens = Zeroizing::new(raw_tokens);
    let tokens = parse_tokens(&raw_tokens)?;
    let token_hashes = tokens
        .iter()
        .map(|token| token_digest(token.as_bytes()))
        .collect::<Result<Vec<_>>>()?;
    let tls_config = tls::load_server_config(&launch.cert, &launch.key)?;
    let listener = TcpListener::bind(launch.listen)
        .await
        .with_context(|| format!("binding ABP listener on {}", launch.listen))?;
    let actual = listener.local_addr()?;
    println!("ABP/1 TLS 1.3 server listening on {actual}");
    println!(
        "Maximum concurrent connections: {}; per-frame limit: 1 MiB",
        launch.max_connections
    );
    println!("Active bearer credentials: {}", token_hashes.len());
    println!(
        "Authorized TCP forwarding targets: {}",
        launch.targets.len()
    );

    let stats = SessionStats::shared();
    if let Some(status_listen) = launch.status_listen {
        status::ensure_loopback_status(status_listen)?;
        let status_listener = TcpListener::bind(status_listen)
            .await
            .with_context(|| format!("binding ABP status listener on {status_listen}"))?;
        let bound = status_listener.local_addr()?;
        println!("ABP status listening on {bound}");
        let stats = Arc::clone(&stats);
        tokio::spawn(async move {
            if let Err(error) = status::serve(status_listener, stats, Instant::now()).await {
                eprintln!("ABP status listener stopped: {error:#}");
            }
        });
    }

    server::run_with_tokens(
        listener,
        tls_config,
        token_hashes,
        launch.targets,
        launch.max_connections,
        stats,
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_one_or_multiple_high_entropy_tokens() {
        let one = "a".repeat(32);
        let parsed = parse_tokens(&one).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].as_str(), one);

        let first = "b".repeat(32);
        let second = "c".repeat(64);
        let parsed = parse_tokens(&format!("{first},{second}")).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].as_str(), first);
        assert_eq!(parsed[1].as_str(), second);
    }

    #[test]
    fn rejects_empty_short_long_and_excessive_token_sets() {
        assert!(parse_tokens("").is_err());
        assert!(parse_tokens(&format!("{},", "a".repeat(32))).is_err());
        assert!(parse_tokens("too-short").is_err());
        assert!(parse_tokens(&"x".repeat(513)).is_err());

        let too_many = vec!["z".repeat(32); 257].join(",");
        assert!(parse_tokens(&too_many).is_err());
    }
}
