use anyhow::{bail, Context, Result};
use std::{fs::File, io::BufReader, path::Path, sync::Arc};
use tokio_rustls::rustls::{
    self,
    pki_types::{CertificateDer, PrivateKeyDer, ServerName},
    ClientConfig, RootCertStore, ServerConfig,
};

pub fn load_server_config(
    certificate_path: impl AsRef<Path>,
    private_key_path: impl AsRef<Path>,
) -> Result<Arc<ServerConfig>> {
    let cert_file = File::open(certificate_path.as_ref()).context("opening server certificate")?;
    let certs: Vec<CertificateDer<'static>> =
        rustls_pemfile::certs(&mut BufReader::new(cert_file))
            .collect::<std::result::Result<Vec<_>, _>>()
            .context("parsing server certificate PEM")?;
    if certs.is_empty() {
        bail!("server certificate file contains no certificates");
    }

    let key_file = File::open(private_key_path.as_ref()).context("opening server private key")?;
    let key: PrivateKeyDer<'static> =
        rustls_pemfile::private_key(&mut BufReader::new(key_file))
            .context("parsing server private key PEM")?
            .ok_or_else(|| anyhow::anyhow!("server private key file contains no supported key"))?;

    let config = ServerConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .context("building TLS 1.3 server configuration")?;
    Ok(Arc::new(config))
}

pub fn load_client_config(ca_path: impl AsRef<Path>) -> Result<Arc<ClientConfig>> {
    let ca_file = File::open(ca_path.as_ref()).context("opening trusted CA certificate")?;
    let certs: Vec<CertificateDer<'static>> = rustls_pemfile::certs(&mut BufReader::new(ca_file))
        .collect::<std::result::Result<Vec<_>, _>>()
        .context("parsing trusted CA certificate PEM")?;
    if certs.is_empty() {
        bail!("CA file contains no certificates");
    }

    let mut roots = RootCertStore::empty();
    for certificate in certs {
        roots
            .add(certificate)
            .context("adding CA certificate to root store")?;
    }

    let config = ClientConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

pub fn server_name(name: &str) -> Result<ServerName<'static>> {
    ServerName::try_from(name.to_owned()).context("invalid TLS server name")
}
