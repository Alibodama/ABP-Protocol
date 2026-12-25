//! Validated configuration documents for ABP nodes.
//!
//! Tokens, passwords, and private keys are rejected if they appear in a file.
//! Supply the bearer token through `ABP_SERVER_TOKEN` or `ABP_TOKEN` instead.

use serde::Deserialize;
use std::net::{IpAddr, SocketAddr};
use thiserror::Error;

const MAX_CONNECTIONS_LIMIT: u32 = 4096;
const MAX_TARGETS: usize = 256;
const MAX_NAME_LEN: usize = 253;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("configuration is not valid TOML: {0}")]
    Toml(String),
    #[error("configuration must set role to \"server\" or \"client\"")]
    MissingRole,
    #[error("{0}")]
    Invalid(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub listen: SocketAddr,
    pub cert: String,
    pub key: String,
    pub max_connections: usize,
    pub allowed_targets: Vec<SocketAddr>,
    pub status_listen: Option<SocketAddr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientMode {
    Echo,
    Forward,
    Socks,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub mode: ClientMode,
    pub server: String,
    pub server_name: String,
    pub ca: String,
    pub local: Option<SocketAddr>,
    pub remote: Option<SocketAddr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeConfig {
    Server(ServerConfig),
    Client(ClientConfig),
}

impl NodeConfig {
    pub fn summary(&self) -> String {
        match self {
            Self::Server(config) => format!(
                "role=server listen={} max_connections={} targets={} status={}",
                config.listen,
                config.max_connections,
                config.allowed_targets.len(),
                config
                    .status_listen
                    .map(|address| address.to_string())
                    .unwrap_or_else(|| "disabled".to_owned())
            ),
            Self::Client(config) => {
                let mode = match config.mode {
                    ClientMode::Echo => "echo",
                    ClientMode::Forward => "forward",
                    ClientMode::Socks => "socks",
                };
                format!(
                    "role=client mode={mode} server={} server_name={}",
                    config.server, config.server_name
                )
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    role: String,
    listen: Option<String>,
    cert: Option<String>,
    key: Option<String>,
    #[serde(default = "default_max_connections")]
    max_connections: u32,
    #[serde(default)]
    allowed_targets: Vec<String>,
    status_listen: Option<String>,
    mode: Option<String>,
    server: Option<String>,
    server_name: Option<String>,
    ca: Option<String>,
    local: Option<String>,
    remote: Option<String>,
}

fn default_max_connections() -> u32 {
    128
}

pub fn parse_config(document: &str) -> Result<NodeConfig, ConfigError> {
    let raw: RawConfig =
        toml::from_str(document).map_err(|error| ConfigError::Toml(error.to_string()))?;
    match raw.role.as_str() {
        "server" => Ok(NodeConfig::Server(parse_server(raw)?)),
        "client" => Ok(NodeConfig::Client(parse_client(raw)?)),
        _ => Err(ConfigError::MissingRole),
    }
}

fn parse_server(raw: RawConfig) -> Result<ServerConfig, ConfigError> {
    reject_client_fields(&raw)?;
    if raw.max_connections == 0 || raw.max_connections > MAX_CONNECTIONS_LIMIT {
        return Err(ConfigError::Invalid(format!(
            "max_connections must be between 1 and {MAX_CONNECTIONS_LIMIT}"
        )));
    }
    if raw.allowed_targets.len() > MAX_TARGETS {
        return Err(ConfigError::Invalid(format!(
            "allowed_targets cannot contain more than {MAX_TARGETS} entries"
        )));
    }
    let mut allowed_targets = Vec::with_capacity(raw.allowed_targets.len());
    for target in &raw.allowed_targets {
        allowed_targets.push(parse_literal_target(target)?);
    }
    Ok(ServerConfig {
        listen: required_socket("listen", raw.listen)?,
        cert: required_path("cert", raw.cert)?,
        key: required_path("key", raw.key)?,
        max_connections: raw.max_connections as usize,
        allowed_targets,
        status_listen: match raw.status_listen {
            Some(value) => Some(parse_loopback("status_listen", &value)?),
            None => None,
        },
    })
}

fn parse_client(raw: RawConfig) -> Result<ClientConfig, ConfigError> {
    if raw.listen.is_some()
        || raw.cert.is_some()
        || raw.key.is_some()
        || raw.status_listen.is_some()
        || !raw.allowed_targets.is_empty()
    {
        return Err(ConfigError::Invalid(
            "client configuration cannot set server-only fields".to_owned(),
        ));
    }
    let mode = match raw.mode.as_deref() {
        Some("echo") => ClientMode::Echo,
        Some("forward") => ClientMode::Forward,
        Some("socks") => ClientMode::Socks,
        _ => {
            return Err(ConfigError::Invalid(
                "client mode must be echo, forward, or socks".to_owned(),
            ))
        }
    };
    let server = required_text("server", raw.server)?;
    if !server.contains(':') || server.len() > 512 {
        return Err(ConfigError::Invalid(
            "server must be a host:port endpoint".to_owned(),
        ));
    }
    let server_name = required_text("server_name", raw.server_name)?;
    if server_name.len() > MAX_NAME_LEN
        || server_name
            .chars()
            .any(|ch| ch.is_whitespace() || ch == '/')
    {
        return Err(ConfigError::Invalid(
            "server_name must be a DNS name without spaces".to_owned(),
        ));
    }
    let local = match raw.local {
        Some(value) => Some(parse_loopback("local", &value)?),
        None => None,
    };
    let remote = match raw.remote {
        Some(value) => Some(parse_literal_target(&value)?),
        None => None,
    };
    match mode {
        ClientMode::Echo => {
            if local.is_some() || remote.is_some() {
                return Err(ConfigError::Invalid(
                    "echo mode does not accept local or remote".to_owned(),
                ));
            }
        }
        ClientMode::Forward => {
            if local.is_none() || remote.is_none() {
                return Err(ConfigError::Invalid(
                    "forward mode requires loopback local and literal remote".to_owned(),
                ));
            }
        }
        ClientMode::Socks => {
            if local.is_none() || remote.is_some() {
                return Err(ConfigError::Invalid(
                    "socks mode requires loopback local and no remote".to_owned(),
                ));
            }
        }
    }
    Ok(ClientConfig {
        mode,
        server,
        server_name,
        ca: required_path("ca", raw.ca)?,
        local,
        remote,
    })
}

fn reject_client_fields(raw: &RawConfig) -> Result<(), ConfigError> {
    if raw.mode.is_some()
        || raw.server.is_some()
        || raw.server_name.is_some()
        || raw.ca.is_some()
        || raw.local.is_some()
        || raw.remote.is_some()
    {
        return Err(ConfigError::Invalid(
            "server configuration cannot set client-only fields".to_owned(),
        ));
    }
    Ok(())
}

fn required_text(name: &str, value: Option<String>) -> Result<String, ConfigError> {
    let value = value.ok_or_else(|| ConfigError::Invalid(format!("{name} is required")))?;
    if value.is_empty() || value.contains('\0') {
        return Err(ConfigError::Invalid(format!("{name} is empty")));
    }
    Ok(value)
}

fn required_path(name: &str, value: Option<String>) -> Result<String, ConfigError> {
    let value = required_text(name, value)?;
    if value.len() > 4096 {
        return Err(ConfigError::Invalid(format!("{name} is too long")));
    }
    Ok(value)
}

fn required_socket(name: &str, value: Option<String>) -> Result<SocketAddr, ConfigError> {
    let value = required_text(name, value)?;
    value
        .parse()
        .map_err(|_| ConfigError::Invalid(format!("{name} must be a literal IP:port")))
}

fn parse_loopback(name: &str, value: &str) -> Result<SocketAddr, ConfigError> {
    let address: SocketAddr = value
        .parse()
        .map_err(|_| ConfigError::Invalid(format!("{name} must be a literal IP:port")))?;
    if !address.ip().is_loopback() {
        return Err(ConfigError::Invalid(format!(
            "{name} must be a loopback address"
        )));
    }
    Ok(address)
}

fn parse_literal_target(value: &str) -> Result<SocketAddr, ConfigError> {
    let address: SocketAddr = value.parse().map_err(|_| {
        ConfigError::Invalid(format!(
            "target {value} must be a literal IP:port, not a domain name"
        ))
    })?;
    match address.ip() {
        IpAddr::V4(_) | IpAddr::V6(_) => Ok(address),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_server_config_and_rejects_embedded_secrets() {
        let config = parse_config(
            r#"
            role = "server"
            listen = "0.0.0.0:8443"
            cert = "server.crt.pem"
            key = "server.key.pem"
            allowed_targets = ["203.0.113.10:443", "[2001:db8::10]:443"]
            status_listen = "127.0.0.1:9090"
            "#,
        )
        .unwrap();
        match config {
            NodeConfig::Server(server) => {
                assert_eq!(server.max_connections, 128);
                assert_eq!(server.allowed_targets.len(), 2);
                assert_eq!(
                    server.status_listen,
                    Some("127.0.0.1:9090".parse().unwrap())
                );
            }
            NodeConfig::Client(_) => panic!("expected server"),
        }

        let rejected = parse_config(
            r#"
            role = "server"
            listen = "127.0.0.1:8443"
            cert = "c.pem"
            key = "k.pem"
            token = "this-must-never-be-stored-in-a-config-file"
            "#,
        );
        assert!(matches!(rejected, Err(ConfigError::Toml(_))));
    }

    #[test]
    fn rejects_public_status_bind_and_domain_targets() {
        let status = parse_config(
            r#"
            role = "server"
            listen = "127.0.0.1:8443"
            cert = "c.pem"
            key = "k.pem"
            status_listen = "0.0.0.0:9090"
            "#,
        );
        assert!(matches!(status, Err(ConfigError::Invalid(_))));

        let domain = parse_config(
            r#"
            role = "server"
            listen = "127.0.0.1:8443"
            cert = "c.pem"
            key = "k.pem"
            allowed_targets = ["example.com:443"]
            "#,
        );
        assert!(matches!(domain, Err(ConfigError::Invalid(_))));
    }

    #[test]
    fn parses_client_modes() {
        let socks = parse_config(
            r#"
            role = "client"
            mode = "socks"
            server = "vpn.example.com:8443"
            server_name = "vpn.example.com"
            ca = "ca.crt.pem"
            local = "127.0.0.1:1080"
            "#,
        )
        .unwrap();
        assert!(matches!(
            socks,
            NodeConfig::Client(ClientConfig {
                mode: ClientMode::Socks,
                ..
            })
        ));

        let open_proxy = parse_config(
            r#"
            role = "client"
            mode = "socks"
            server = "vpn.example.com:8443"
            server_name = "vpn.example.com"
            ca = "ca.crt.pem"
            local = "0.0.0.0:1080"
            "#,
        );
        assert!(matches!(open_proxy, Err(ConfigError::Invalid(_))));
    }
}
