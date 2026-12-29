use abp_node::socks5_udp::parse_datagram;
use rcgen::generate_simple_self_signed;
use std::{
    fs,
    net::{SocketAddr, TcpListener as StdTcpListener},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream, UdpSocket},
    time::{sleep, timeout},
};

const TOKEN: &str = "ABP-cli-process-test-token-32-bytes-minimum";

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("abp-cli-smoke-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).expect("create test directory");
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct ChildGuard(Child);

impl ChildGuard {
    fn spawn(command: &mut Command) -> Self {
        Self(command.spawn().expect("spawn ABP process"))
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn unused_tcp_addr() -> SocketAddr {
    let listener = StdTcpListener::bind("127.0.0.1:0").expect("reserve loopback port");
    listener.local_addr().expect("read reserved address")
}

async fn connect_when_ready(address: SocketAddr) -> TcpStream {
    for _ in 0..80 {
        match timeout(Duration::from_millis(250), TcpStream::connect(address)).await {
            Ok(Ok(stream)) => return stream,
            _ => sleep(Duration::from_millis(50)).await,
        }
    }
    panic!("ABP listener did not become ready at {address}");
}

async fn wait_for_listener(address: SocketAddr) {
    drop(connect_when_ready(address).await);
}

async fn start_tcp_echo() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind TCP echo target");
    let address = listener.local_addr().expect("read TCP echo address");
    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buffer = [0u8; 4096];
                loop {
                    match stream.read(&mut buffer).await {
                        Ok(0) | Err(_) => break,
                        Ok(length) => {
                            if stream.write_all(&buffer[..length]).await.is_err() {
                                break;
                            }
                        }
                    }
                }
            });
        }
    });
    address
}

async fn start_udp_echo() -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0")
        .await
        .expect("bind UDP echo target");
    let address = socket.local_addr().expect("read UDP echo address");
    tokio::spawn(async move {
        let mut buffer = [0u8; 65_535];
        while let Ok((length, peer)) = socket.recv_from(&mut buffer).await {
            let _ = socket.send_to(&buffer[..length], peer).await;
        }
    });
    address
}

#[tokio::test]
async fn shipped_cli_programs_run_real_echo_tcp_forward_and_socks5_tcp_udp_flows() {
    let temp = TempDir::new();
    let certified = generate_simple_self_signed(vec!["localhost".to_owned()])
        .expect("generate test certificate");
    let ca_path = temp.join("ca.crt.pem");
    let cert_path = temp.join("server.crt.pem");
    let key_path = temp.join("server.key.pem");
    fs::write(&ca_path, certified.cert.pem()).expect("write test CA");
    fs::write(&cert_path, certified.cert.pem()).expect("write server certificate");
    fs::write(&key_path, certified.signing_key.serialize_pem()).expect("write server private key");

    let tcp_target = start_tcp_echo().await;
    let udp_target = start_udp_echo().await;
    let server_address = unused_tcp_addr();
    let allowed_targets = format!("{tcp_target},{udp_target}");

    let server = ChildGuard::spawn(
        Command::new(env!("CARGO_BIN_EXE_abp-server"))
            .arg("--listen")
            .arg(server_address.to_string())
            .arg("--cert")
            .arg(&cert_path)
            .arg("--key")
            .arg(&key_path)
            .env("ABP_SERVER_TOKEN", TOKEN)
            .env("ABP_ALLOWED_TARGETS", &allowed_targets)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    );
    wait_for_listener(server_address).await;

    // Exercise the actual abp-client executable and its TLS/token configuration.
    let output = Command::new(env!("CARGO_BIN_EXE_abp-client"))
        .arg("--addr")
        .arg(server_address.to_string())
        .arg("--server-name")
        .arg("localhost")
        .arg("--ca")
        .arg(&ca_path)
        .arg("--message")
        .arg("CLI echo integration")
        .env("ABP_TOKEN", TOKEN)
        .output()
        .expect("run abp-client");
    assert!(
        output.status.success(),
        "abp-client failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "CLI echo integration"
    );

    // Exercise the actual fixed-target forwarder binary.
    let forward_address = unused_tcp_addr();
    let forward = ChildGuard::spawn(
        Command::new(env!("CARGO_BIN_EXE_abp-forward"))
            .arg("--local")
            .arg(forward_address.to_string())
            .arg("--addr")
            .arg(server_address.to_string())
            .arg("--server-name")
            .arg("localhost")
            .arg("--ca")
            .arg(&ca_path)
            .arg("--remote")
            .arg(tcp_target.to_string())
            .env("ABP_TOKEN", TOKEN)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    );
    let mut forwarded = connect_when_ready(forward_address).await;
    let tcp_payload = b"binary TCP forward smoke";
    forwarded.write_all(tcp_payload).await.unwrap();
    let mut tcp_response = vec![0u8; tcp_payload.len()];
    timeout(
        Duration::from_secs(5),
        forwarded.read_exact(&mut tcp_response),
    )
    .await
    .expect("TCP forward response timed out")
    .unwrap();
    assert_eq!(tcp_response, tcp_payload);

    // Exercise SOCKS5 CONNECT using the shipped abp-socks executable.
    let socks_address = unused_tcp_addr();
    let socks = ChildGuard::spawn(
        Command::new(env!("CARGO_BIN_EXE_abp-socks"))
            .arg("--local")
            .arg(socks_address.to_string())
            .arg("--addr")
            .arg(server_address.to_string())
            .arg("--server-name")
            .arg("localhost")
            .arg("--ca")
            .arg(&ca_path)
            .env("ABP_TOKEN", TOKEN)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    );

    let mut connect_control = connect_when_ready(socks_address).await;
    connect_control.write_all(&[5, 1, 0]).await.unwrap();
    let mut method_reply = [0u8; 2];
    connect_control.read_exact(&mut method_reply).await.unwrap();
    assert_eq!(method_reply, [5, 0]);

    let tcp_port = tcp_target.port().to_be_bytes();
    connect_control
        .write_all(&[5, 1, 0, 1, 127, 0, 0, 1, tcp_port[0], tcp_port[1]])
        .await
        .unwrap();
    let mut connect_reply = [0u8; 10];
    connect_control
        .read_exact(&mut connect_reply)
        .await
        .unwrap();
    assert_eq!(&connect_reply[..4], &[5, 0, 0, 1]);

    let socks_tcp_payload = b"binary SOCKS5 CONNECT smoke";
    connect_control.write_all(socks_tcp_payload).await.unwrap();
    let mut socks_tcp_response = vec![0u8; socks_tcp_payload.len()];
    timeout(
        Duration::from_secs(5),
        connect_control.read_exact(&mut socks_tcp_response),
    )
    .await
    .expect("SOCKS5 CONNECT response timed out")
    .unwrap();
    assert_eq!(socks_tcp_response, socks_tcp_payload);

    // Exercise SOCKS5 UDP ASSOCIATE through the actual client and server processes.
    let mut udp_control = connect_when_ready(socks_address).await;
    udp_control.write_all(&[5, 1, 0]).await.unwrap();
    udp_control.read_exact(&mut method_reply).await.unwrap();
    assert_eq!(method_reply, [5, 0]);
    udp_control
        .write_all(&[5, 3, 0, 1, 0, 0, 0, 0, 0, 0])
        .await
        .unwrap();
    let mut associate_reply = [0u8; 10];
    udp_control.read_exact(&mut associate_reply).await.unwrap();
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
    let mut udp_request = vec![0, 0, 0, 1];
    udp_request.extend_from_slice(&std::net::Ipv4Addr::LOCALHOST.octets());
    udp_request.extend_from_slice(&udp_target.port().to_be_bytes());
    udp_request.extend_from_slice(b"binary SOCKS5 UDP smoke");
    application_udp
        .send_to(&udp_request, relay_address)
        .await
        .unwrap();

    let mut udp_response = [0u8; 256];
    let (length, _) = timeout(
        Duration::from_secs(5),
        application_udp.recv_from(&mut udp_response),
    )
    .await
    .expect("SOCKS5 UDP response timed out")
    .unwrap();
    let parsed = parse_datagram(&udp_response[..length]).unwrap();
    assert_eq!(parsed.host, "127.0.0.1");
    assert_eq!(parsed.port, udp_target.port());
    assert_eq!(parsed.payload, b"binary SOCKS5 UDP smoke");

    // Keep explicit bindings until all process assertions complete; Drop kills
    // and waits for every child even if an assertion above fails.
    drop(udp_control);
    drop(connect_control);
    drop(forwarded);
    drop(application_udp);
    drop(socks);
    drop(forward);
    drop(server);
}

#[test]
fn all_cli_binaries_report_the_package_version_without_runtime_configuration() {
    let binaries = [
        (env!("CARGO_BIN_EXE_abp-server"), "abp-server"),
        (env!("CARGO_BIN_EXE_abp-client"), "abp-client"),
        (env!("CARGO_BIN_EXE_abp-forward"), "abp-forward"),
        (env!("CARGO_BIN_EXE_abp-socks"), "abp-socks"),
        (env!("CARGO_BIN_EXE_abp-manager"), "abp-manager"),
    ];

    for (binary_path, binary_name) in binaries {
        for flag in ["--version", "-V"] {
            let output = Command::new(binary_path)
                .arg(flag)
                .output()
                .unwrap_or_else(|error| panic!("failed to run {binary_name} {flag}: {error}"));
            assert!(
                output.status.success(),
                "{binary_name} {flag} failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let actual = String::from_utf8(output.stdout)
                .expect("version output must be UTF-8")
                .trim()
                .to_owned();
            let expected = format!("{binary_name} {}", env!("CARGO_PKG_VERSION"));
            assert_eq!(
                actual,
                expected,
                "unexpected output from {binary_name} {flag}"
            );
        }
    }
}
