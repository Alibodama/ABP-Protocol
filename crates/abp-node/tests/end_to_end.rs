use abp_node::{
    client,
    client::{forward_socket, socks5_forward_socket},
    server::serve_connection,
    stats::SessionStats,
    token_digest,
};
use rcgen::generate_simple_self_signed;
use rustls_pki_types::pem::PemObject;
use std::{collections::HashSet, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream, UdpSocket},
    task::JoinHandle,
    time::timeout,
};
use tokio_rustls::{
    rustls::{
        self,
        pki_types::{CertificateDer, PrivateKeyDer},
        ClientConfig, RootCertStore, ServerConfig,
    },
    server::TlsAcceptor,
};
use zeroize::Zeroizing;

const TOKEN: &[u8] = b"ABP-test-token-which-is-longer-than-32-bytes";

fn test_tls_configs() -> (Arc<ServerConfig>, Arc<ClientConfig>) {
    let certified = generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let cert_pem = certified.cert.pem();
    let key_pem = certified.signing_key.serialize_pem();
    let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_slice_iter(cert_pem.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let key: PrivateKeyDer<'static> = PrivateKeyDer::from_pem_slice(key_pem.as_bytes()).unwrap();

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
        serve_connection(
            socket,
            acceptor,
            token_hash,
            allowed_targets,
            SessionStats::shared(),
        )
        .await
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
        serve_connection(
            socket,
            acceptor,
            token_hash,
            allowed_targets,
            SessionStats::shared(),
        )
        .await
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
async fn rejects_tcp_destinations_not_in_the_server_allowlist() {
    let target_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target_address = target_listener.local_addr().unwrap();
    let (abp_address, server_task, client_config) = start_server(HashSet::new()).await;

    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(String::from_utf8(TOKEN.to_vec()).unwrap()));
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

    let _application = TcpStream::connect(local_address).await.unwrap();
    assert!(forward_task.await.unwrap().is_err());
    assert!(server_task.await.unwrap().is_err());
    assert!(
        timeout(Duration::from_millis(100), target_listener.accept())
            .await
            .is_err(),
        "the server must not connect to a target absent from its allowlist"
    );
}

#[tokio::test]
async fn socks5_connects_through_abp_to_an_allowlisted_target() {
    let target_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target_address = target_listener.local_addr().unwrap();
    let target_task = tokio::spawn(async move {
        let (mut socket, _) = target_listener.accept().await.unwrap();
        let mut payload = [0u8; 18];
        socket.read_exact(&mut payload).await.unwrap();
        socket.write_all(&payload).await.unwrap();
        socket.shutdown().await.unwrap();
        let mut peer_fin = [0u8; 1];
        assert_eq!(socket.read(&mut peer_fin).await.unwrap(), 0);
    });

    let mut allowed = HashSet::new();
    allowed.insert(target_address);
    let (abp_address, server_task, client_config) = start_server(allowed).await;

    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(String::from_utf8(TOKEN.to_vec()).unwrap()));
    let socks_task = tokio::spawn(async move {
        let (local_socket, _) = local_listener.accept().await.unwrap();
        socks5_forward_socket(local_socket, abp_address, "localhost", client_config, token).await
    });

    let mut application = TcpStream::connect(local_address).await.unwrap();
    application.write_all(&[5, 1, 0]).await.unwrap();
    let mut method_reply = [0u8; 2];
    application.read_exact(&mut method_reply).await.unwrap();
    assert_eq!(method_reply, [5, 0]);

    let port = target_address.port().to_be_bytes();
    let request = [5, 1, 0, 1, 127, 0, 0, 1, port[0], port[1]];
    application.write_all(&request).await.unwrap();
    let mut connect_reply = [0u8; 10];
    application.read_exact(&mut connect_reply).await.unwrap();
    assert_eq!(&connect_reply[..4], &[5, 0, 0, 1]);

    let payload = b"SOCKS5 through ABP";
    assert_eq!(payload.len(), 18);
    application.write_all(payload).await.unwrap();
    let mut response = vec![0u8; payload.len()];
    application.read_exact(&mut response).await.unwrap();
    assert_eq!(&response, payload);
    let mut eof = [0u8; 1];
    assert_eq!(application.read(&mut eof).await.unwrap(), 0);
    application.shutdown().await.unwrap();

    socks_task.await.unwrap().unwrap();
    target_task.await.unwrap();
    server_task.await.unwrap().unwrap();
}

#[tokio::test]
async fn socks5_udp_associate_relays_allowlisted_datagrams_through_tls() {
    let target = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let target_address = target.local_addr().unwrap();
    let target_task = tokio::spawn(async move {
        let mut buffer = [0u8; 256];
        let (length, peer) = target.recv_from(&mut buffer).await.unwrap();
        target.send_to(&buffer[..length], peer).await.unwrap();
    });

    let mut allowed = HashSet::new();
    allowed.insert(target_address);
    let (abp_address, server_task, client_config) = start_server(allowed).await;

    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(String::from_utf8(TOKEN.to_vec()).unwrap()));
    let socks_task = tokio::spawn(async move {
        let (local_socket, _) = local_listener.accept().await.unwrap();
        socks5_forward_socket(local_socket, abp_address, "localhost", client_config, token).await
    });

    let mut control = TcpStream::connect(local_address).await.unwrap();
    control.write_all(&[5, 1, 0]).await.unwrap();
    let mut method_reply = [0u8; 2];
    control.read_exact(&mut method_reply).await.unwrap();
    assert_eq!(method_reply, [5, 0]);

    // UDP ASSOCIATE with an unspecified relay address, as used by SOCKS5 clients.
    control
        .write_all(&[5, 3, 0, 1, 0, 0, 0, 0, 0, 0])
        .await
        .unwrap();
    let mut associate_reply = [0u8; 10];
    control.read_exact(&mut associate_reply).await.unwrap();
    assert_eq!(&associate_reply[..4], &[5, 0, 0, 1]);
    let relay_address = SocketAddr::new(
        std::net::IpAddr::V4(std::net::Ipv4Addr::new(
            associate_reply[4],
            associate_reply[5],
            associate_reply[6],
            associate_reply[7],
        )),
        u16::from_be_bytes([associate_reply[8], associate_reply[9]]),
    );

    let application_udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let mut request = vec![0, 0, 0, 1];
    match target_address {
        SocketAddr::V4(address) => request.extend_from_slice(&address.ip().octets()),
        SocketAddr::V6(_) => panic!("test target must be IPv4"),
    }
    request.extend_from_slice(&target_address.port().to_be_bytes());
    request.extend_from_slice(b"udp over ABP");
    application_udp
        .send_to(&request, relay_address)
        .await
        .unwrap();

    let mut response = [0u8; 256];
    let (response_length, _) = timeout(
        Duration::from_secs(5),
        application_udp.recv_from(&mut response),
    )
    .await
    .expect("SOCKS5 UDP response timed out")
    .unwrap();
    let decoded = abp_node::socks5_udp::parse_datagram(&response[..response_length]).unwrap();
    assert_eq!(decoded.host, target_address.ip().to_string());
    assert_eq!(decoded.port, target_address.port());
    assert_eq!(decoded.payload, b"udp over ABP");

    drop(control);
    socks_task.await.unwrap().unwrap();
    target_task.await.unwrap();
    server_task.await.unwrap().unwrap();
}

#[tokio::test]
async fn socks5_udp_associate_relays_allowlisted_ipv6_datagrams() {
    let target = match UdpSocket::bind("[::1]:0").await {
        Ok(target) => target,
        Err(error) => {
            eprintln!("skipping IPv6 UDP integration test: {error}");
            return;
        }
    };
    let target_address = target.local_addr().unwrap();
    let target_task = tokio::spawn(async move {
        let mut buffer = [0u8; 256];
        let (length, peer) = target.recv_from(&mut buffer).await.unwrap();
        target.send_to(&buffer[..length], peer).await.unwrap();
    });

    let mut allowed = HashSet::new();
    allowed.insert(target_address);
    let (abp_address, server_task, client_config) = start_server(allowed).await;

    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(String::from_utf8(TOKEN.to_vec()).unwrap()));
    let socks_task = tokio::spawn(async move {
        let (local_socket, _) = local_listener.accept().await.unwrap();
        socks5_forward_socket(local_socket, abp_address, "localhost", client_config, token).await
    });

    let mut control = TcpStream::connect(local_address).await.unwrap();
    control.write_all(&[5, 1, 0]).await.unwrap();
    let mut method_reply = [0u8; 2];
    control.read_exact(&mut method_reply).await.unwrap();
    assert_eq!(method_reply, [5, 0]);

    control
        .write_all(&[5, 3, 0, 1, 0, 0, 0, 0, 0, 0])
        .await
        .unwrap();
    let mut associate_reply = [0u8; 10];
    control.read_exact(&mut associate_reply).await.unwrap();
    assert_eq!(&associate_reply[..4], &[5, 0, 0, 1]);
    let relay_address = SocketAddr::new(
        std::net::IpAddr::V4(std::net::Ipv4Addr::new(
            associate_reply[4],
            associate_reply[5],
            associate_reply[6],
            associate_reply[7],
        )),
        u16::from_be_bytes([associate_reply[8], associate_reply[9]]),
    );

    let application_udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let mut request = vec![0, 0, 0, 4];
    match target_address {
        SocketAddr::V6(address) => request.extend_from_slice(&address.ip().octets()),
        SocketAddr::V4(_) => panic!("test target must be IPv6"),
    }
    request.extend_from_slice(&target_address.port().to_be_bytes());
    request.extend_from_slice(b"udp over IPv6");
    application_udp
        .send_to(&request, relay_address)
        .await
        .unwrap();

    let mut response = [0u8; 256];
    let (response_length, _) = timeout(
        Duration::from_secs(5),
        application_udp.recv_from(&mut response),
    )
    .await
    .expect("SOCKS5 IPv6 UDP response timed out")
    .unwrap();
    let decoded = abp_node::socks5_udp::parse_datagram(&response[..response_length]).unwrap();
    assert_eq!(decoded.host, "::1");
    assert_eq!(decoded.port, target_address.port());
    assert_eq!(decoded.payload, b"udp over IPv6");

    drop(control);
    socks_task.await.unwrap().unwrap();
    target_task.await.unwrap();
    server_task.await.unwrap().unwrap();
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
        let mut peer_fin = [0u8; 1];
        assert_eq!(socket.read(&mut peer_fin).await.unwrap(), 0);
    });

    let mut allowed = HashSet::new();
    allowed.insert(target_address);
    let (abp_address, server_task, client_config) = start_server(allowed).await;

    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(String::from_utf8(TOKEN.to_vec()).unwrap()));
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
    let mut eof = [0u8; 1];
    assert_eq!(application.read(&mut eof).await.unwrap(), 0);
    application.shutdown().await.unwrap();

    forward_task.await.unwrap().unwrap();
    target_task.await.unwrap();
    server_task.await.unwrap().unwrap();
}

#[tokio::test]
async fn client_rejects_a_mismatched_server_name() {
    let (address, server_task, client_config) = start_server(HashSet::new()).await;

    let result = client::exchange(
        address,
        "not-localhost.example",
        client_config,
        TOKEN,
        b"must not be sent",
    )
    .await;
    assert!(result.is_err());
    assert!(server_task.await.unwrap().is_err());
}

#[tokio::test]
async fn client_rejects_an_untrusted_server_certificate() {
    let (server_config, _) = test_tls_configs();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let acceptor = Arc::new(TlsAcceptor::from(server_config));
    let token_hash = Arc::new(token_digest(TOKEN).unwrap());
    let allowed_targets = Arc::new(HashSet::new());
    let server_task = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        serve_connection(
            socket,
            acceptor,
            token_hash,
            allowed_targets,
            SessionStats::shared(),
        )
        .await
    });

    let untrusted_config = ClientConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
        .with_root_certificates(RootCertStore::empty())
        .with_no_client_auth();
    let result = client::exchange(
        address,
        "localhost",
        Arc::new(untrusted_config),
        TOKEN,
        b"must not be sent",
    )
    .await;
    assert!(result.is_err());
    assert!(server_task.await.unwrap().is_err());
}

#[tokio::test]
async fn socks5_udp_associate_never_sends_to_unallowlisted_targets() {
    let target = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let target_address = target.local_addr().unwrap();
    let target_task = tokio::spawn(async move {
        let mut buffer = [0u8; 128];
        timeout(Duration::from_millis(300), target.recv_from(&mut buffer)).await
    });

    // An empty allowlist must reject this destination before any UDP packet
    // reaches the local upstream socket.
    let (abp_address, server_task, client_config) = start_server(HashSet::new()).await;
    let local_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let local_address = local_listener.local_addr().unwrap();
    let token = Arc::new(Zeroizing::new(String::from_utf8(TOKEN.to_vec()).unwrap()));
    let socks_task = tokio::spawn(async move {
        let (local_socket, _) = local_listener.accept().await.unwrap();
        socks5_forward_socket(local_socket, abp_address, "localhost", client_config, token).await
    });

    let mut control = TcpStream::connect(local_address).await.unwrap();
    control.write_all(&[5, 1, 0]).await.unwrap();
    let mut method_reply = [0u8; 2];
    control.read_exact(&mut method_reply).await.unwrap();
    assert_eq!(method_reply, [5, 0]);

    control
        .write_all(&[5, 3, 0, 1, 0, 0, 0, 0, 0, 0])
        .await
        .unwrap();
    let mut associate_reply = [0u8; 10];
    control.read_exact(&mut associate_reply).await.unwrap();
    assert_eq!(&associate_reply[..4], &[5, 0, 0, 1]);
    let relay_address = SocketAddr::new(
        std::net::IpAddr::V4(std::net::Ipv4Addr::new(
            associate_reply[4],
            associate_reply[5],
            associate_reply[6],
            associate_reply[7],
        )),
        u16::from_be_bytes([associate_reply[8], associate_reply[9]]),
    );

    let application_udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let mut request = vec![0, 0, 0, 1];
    match target_address {
        SocketAddr::V4(address) => request.extend_from_slice(&address.ip().octets()),
        SocketAddr::V6(_) => panic!("test target must be IPv4"),
    }
    request.extend_from_slice(&target_address.port().to_be_bytes());
    request.extend_from_slice(b"must not leave the server");
    application_udp
        .send_to(&request, relay_address)
        .await
        .unwrap();

    let socks_result = timeout(Duration::from_secs(5), socks_task)
        .await
        .expect("SOCKS5 client should notice the rejected UDP destination")
        .unwrap();
    assert!(
        socks_result.is_err(),
        "the rejected upstream must close the association"
    );
    assert!(server_task.await.unwrap().is_err());

    let target_result = target_task.await.unwrap();
    assert!(
        target_result.is_err(),
        "an unallowlisted UDP destination must never receive a datagram"
    );

    drop(control);
    drop(application_udp);
}

#[tokio::test]
async fn server_accepts_a_secondary_active_credential() {
    const SECOND_TOKEN: &[u8] = b"ABP-secondary-token-also-longer-than-32-bytes";

    let (server_config, client_config) = test_tls_configs();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let acceptor = Arc::new(TlsAcceptor::from(server_config));
    let token_hashes = Arc::new(vec![
        token_digest(TOKEN).unwrap(),
        token_digest(SECOND_TOKEN).unwrap(),
    ]);
    let allowed_targets = Arc::new(HashSet::new());

    let server_task = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        abp_node::server::serve_connection_with_tokens(
            socket,
            acceptor,
            token_hashes,
            allowed_targets,
            SessionStats::shared(),
        )
        .await
    });

    let response = client::exchange(
        address,
        "localhost",
        client_config,
        SECOND_TOKEN,
        b"authenticated with the secondary credential",
    )
    .await
    .unwrap();
    assert_eq!(response, b"authenticated with the secondary credential");
    server_task.await.unwrap().unwrap();
}
