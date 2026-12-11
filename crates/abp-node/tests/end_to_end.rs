use abp_node::{
    client,
    client::forward_socket,
    server::serve_connection,
    token_digest,
};
use rcgen::generate_simple_self_signed;
use std::{collections::HashSet, io::Cursor, net::SocketAddr, sync::Arc};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};
use tokio_rustls::{
    rustls::{self, pki_types::CertificateDer, ClientConfig, RootCertStore, ServerConfig},
    server::TlsAcceptor,
};
use zeroize::Zeroizing;

const TOKEN: &[u8] = b"ABP-test-token-which-is-longer-than-32-bytes";

fn test_tls_configs() -> (Arc<ServerConfig>, Arc<ClientConfig>) {
    let certified = generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let cert_pem = certified.cert.pem();
    let key_pem = certified.signing_key.serialize_pem();
    let certs: Vec<CertificateDer<'static>> =
        rustls_pemfile::certs(&mut Cursor::new(cert_pem.as_bytes()))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
    let key = rustls_pemfile::private_key(&mut Cursor::new(key_pem.as_bytes()))
        .unwrap()
        .unwrap();

    let server = ServerConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
        .with_no_client_auth()
        .with_single_cert(certs.clone(), key)
        .unwrap();

    let mut roots = RootCertStore::empty();
    roots.add(certs[0].clone()).unwrap();
    let client = ClientConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
        .with_root_certificates(roots)
        .with_no_client_auth();

    (Arc::new(server), Arc::new(client))
}

async fn start_server(
    allowed_targets: HashSet<SocketAddr>,
) -> (
    SocketAddr,
    JoinHandle<anyhow::Result<()>>,
    Arc<ClientConfig>,
) {
    let (server_config, client_config) = test_tls_configs();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let acceptor = Arc::new(TlsAcceptor::from(server_config));
    let token_hash = Arc::new(token_digest(TOKEN).unwrap());
    let allowed_targets = Arc::new(allowed_targets);

    let task = tokio::spawn(async move {
        let (socket, _) = listener.accept().await?;
        serve_connection(socket, acceptor, token_hash, allowed_targets).await
    });
    (address, task, client_config)
}

#[tokio::test]
async fn tls13_authenticated_client_and_server_exchange_data() {
    let (address, server_task, client_config) = start_server(HashSet::new()).await;
    let response = client::exchange(
        address,
        "localhost",
        client_config,
        TOKEN,
        b"end-to-end ABP payload",
    )
    .await
    .unwrap();
    assert_eq!(response, b"end-to-end ABP payload");
    server_task.await.unwrap().unwrap();
}

#[tokio::test]
async fn server_rejects_wrong_authentication_token() {
    let (server_config, client_config) = test_tls_configs();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let acceptor = Arc::new(TlsAcceptor::from(server_config));
    let token_hash = Arc::new(token_digest(TOKEN).unwrap());
    let allowed_targets = Arc::new(HashSet::new());
    let server_task = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        serve_connection(socket, acceptor, token_hash, allowed_targets).await
    });

    let wrong_token = Zeroizing::new(b"a-different-token-that-is-also-long-enough".to_vec());
    let result = client::exchange(
        address,
        "localhost",
        client_config,
        &wrong_token[..],
        b"must not be echoed",
    )
    .await;
    assert!(result.is_err());
    assert!(server_task.await.unwrap().is_err());
}

#[tokio::test]
async fn forwards_tcp_data_only_to_an_explicitly_allowed_target() {
    let target_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target_address = target_listener.local_addr().unwrap();
    let target_task = tokio::spawn(async move {
        let (mut socket, _) = target_listener.accept().await.unwrap();
        let mut payload = [0u8; 12];
        socket.read_exact(&mut payload).await.unwrap();
        socket.write_all(&payload).await.unwrap();
        socket.shutdown().await.unwrap();
    });

    let mut allowed = HashSet::new();
    allowed.insert(target_address);
    let (abp_address, server_task, client_config) = start_server(allowed).await;

    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(
        String::from_utf8(TOKEN.to_vec()).unwrap(),
    ));
    let forward_task = tokio::spawn(async move {
        let (local_socket, _) = local_listener.accept().await.unwrap();
        forward_socket(
            local_socket,
            abp_address,
            "localhost",
            client_config,
            token,
            target_address,
        )
        .await
    });

    let mut application = TcpStream::connect(local_address).await.unwrap();
    application.write_all(b"tunnel proof").await.unwrap();
    let mut response = [0u8; 12];
    application.read_exact(&mut response).await.unwrap();
    assert_eq!(&response, b"tunnel proof");

    forward_task.await.unwrap().unwrap();
    target_task.await.unwrap();
    server_task.await.unwrap().unwrap();
}
