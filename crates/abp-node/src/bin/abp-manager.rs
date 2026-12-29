use abp_config::parse_config;
use anyhow::{bail, Context, Result};
use std::{
    env, fs,
    io::{Read, Write},
    net::TcpStream,
    time::Duration,
};

fn option(args: &[String], name: &str) -> Result<String> {
    let index = args
        .iter()
        .position(|value| value == name)
        .ok_or_else(|| anyhow::anyhow!("missing required option {name}"))?;
    args.get(index + 1)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("missing value for {name}"))
}

fn print_help() {
    println!("Usage:");
    println!("  abp-manager validate CONFIG.toml");
    println!("  abp-manager status --addr 127.0.0.1:9090");
    println!();
    println!("validate checks an ABP configuration file and refuses embedded secrets.");
    println!("status reads the loopback diagnostics endpoint. It does not reveal tokens.");
}

fn validate(path: &str) -> Result<()> {
    let document = fs::read_to_string(path).with_context(|| format!("reading {path}"))?;
    let config = parse_config(&document).map_err(|error| anyhow::anyhow!(error))?;
    println!("{}", config.summary());
    println!("configuration is valid");
    Ok(())
}

fn status(address: &str) -> Result<()> {
    let mut stream =
        TcpStream::connect(address).with_context(|| format!("connecting to {address}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    stream.write_all(b"GET /status HTTP/1.0\r\nConnection: close\r\n\r\n")?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    let body = response
        .split("\r\n\r\n")
        .nth(1)
        .context("status response did not contain a body")?;
    if !response.starts_with("HTTP/1.0 200") && !response.starts_with("HTTP/1.1 200") {
        bail!("status endpoint returned an error: {body}");
    }
    println!("{body}");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args
        .iter()
        .any(|value| value == "--version" || value == "-V")
    {
        println!("abp-manager {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.len() < 2 || args.iter().any(|value| value == "--help" || value == "-h") {
        print_help();
        return Ok(());
    }
    match args[1].as_str() {
        "validate" => {
            let path = args
                .get(2)
                .context("validate requires a configuration path")?;
            validate(path)
        }
        "status" => status(&option(&args, "--addr")?),
        other => bail!("unknown command {other}"),
    }
}
