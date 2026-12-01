//! Direct provider HTTP and WebSocket connections.
//!
//! Mimi never routes provider traffic through a proxy: neither a configured
//! one nor one inherited from the OS or `HTTP(S)_PROXY`/`ALL_PROXY` variables.
//! Every request goes straight to the provider's own host with that host's TLS
//! verification.
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::{
    handshake::client::{Request, Response},
    Error,
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

/// The one builder for provider HTTP clients. `no_proxy` keeps reqwest from
/// adopting environment proxies, and redirects are off so a provider response
/// cannot forward credential headers to a different destination.
pub fn http_client_builder() -> reqwest::ClientBuilder {
    // This can be the process's first HTTPS client, before any WebSocket
    // session has installed the process-wide rustls provider.
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
}

/// The outer clients retain their provider-specific readiness timeout. This
/// bound also covers TCP connect, destination TLS and the WebSocket upgrade.
pub async fn websocket(
    request: Request,
) -> Result<(WebSocketStream<MaybeTlsStream<TcpStream>>, Response), Error> {
    websocket_configured(request, None).await
}

/// Recognition-only protocols may impose a tighter incoming JSON bound.
/// Other providers retain their existing limits, including output audio.
pub async fn websocket_with_message_limit(
    request: Request,
    maximum_bytes: usize,
) -> Result<(WebSocketStream<MaybeTlsStream<TcpStream>>, Response), Error> {
    let config = tokio_tungstenite::tungstenite::protocol::WebSocketConfig::default()
        .max_message_size(Some(maximum_bytes))
        .max_frame_size(Some(maximum_bytes));
    websocket_configured(request, Some(config)).await
}

async fn websocket_configured(
    request: Request,
    config: Option<tokio_tungstenite::tungstenite::protocol::WebSocketConfig>,
) -> Result<(WebSocketStream<MaybeTlsStream<TcpStream>>, Response), Error> {
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let destination =
            url::Url::parse(&request.uri().to_string()).map_err(|_| connection_error())?;
        let host = match destination.host().ok_or_else(connection_error)? {
            url::Host::Domain(domain) => domain.to_owned(),
            url::Host::Ipv4(address) => address.to_string(),
            url::Host::Ipv6(address) => address.to_string(),
        };
        let port = destination
            .port_or_known_default()
            .ok_or_else(connection_error)?;
        let socket = TcpStream::connect((host.as_str(), port))
            .await
            .map_err(|_| connection_error())?;
        // Small audio/control frames should not wait for Nagle aggregation.
        // Install the policy before destination TLS and the WS upgrade.
        socket.set_nodelay(true).map_err(|_| connection_error())?;
        let _ = rustls::crypto::ring::default_provider().install_default();
        tokio_tungstenite::client_async_tls_with_config(request, socket, config, None).await
    })
    .await
    .map_err(|_| connection_error())?
}

fn connection_error() -> Error {
    Error::Io(std::io::Error::other("provider_network_connection_failed"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::{SinkExt, StreamExt};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;

    #[test]
    fn http_builder_works_before_any_provider_session() {
        const FLAG: &str = "MIMI_TEST_FRESH_NETWORK_HTTP_BUILDER";
        const TEST: &str =
            "clients::transport::provider_network::tests::http_builder_works_before_any_provider_session";
        if std::env::var(FLAG).as_deref() == Ok("1") {
            assert!(rustls::crypto::CryptoProvider::get_default().is_none());
            assert!(http_client_builder().build().is_ok());
            return;
        }
        // Other tests initialize the process-global provider, which would hide
        // a first-request panic, so the check runs in a fresh test process.
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", TEST, "--nocapture"])
            .env(FLAG, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "fresh HTTP builder failed: {stdout} {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    async fn assert_ordered_frames(socket: &mut WebSocketStream<TcpStream>) {
        use tokio_tungstenite::tungstenite::Message;
        for bytes in [b"first".as_slice(), b"second".as_slice()] {
            assert_eq!(
                socket.next().await.unwrap().unwrap(),
                Message::Binary(bytes.to_vec().into())
            );
        }
        let Message::Ping(payload) = socket.next().await.unwrap().unwrap() else {
            panic!("expected synthetic health ping after the ordered data frames");
        };
        assert_eq!(payload.as_ref(), b"health");
        socket.send(Message::Pong(payload)).await.unwrap();
    }

    async fn assert_low_latency_frame_exchange(
        mut socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
    ) {
        use tokio_tungstenite::tungstenite::Message;
        let MaybeTlsStream::Plain(tcp) = socket.get_ref() else {
            panic!("expected the fixture's plaintext TCP connection");
        };
        assert!(
            tcp.nodelay().unwrap(),
            "the actual connected socket must disable Nagle"
        );
        for bytes in [b"first".as_slice(), b"second".as_slice()] {
            socket
                .send(Message::Binary(bytes.to_vec().into()))
                .await
                .unwrap();
        }
        socket
            .send(Message::Ping(b"health".to_vec().into()))
            .await
            .unwrap();
        assert_eq!(
            socket.next().await.unwrap().unwrap(),
            Message::Pong(b"health".to_vec().into())
        );
    }

    async fn read_header(socket: &mut TcpStream) -> String {
        let mut bytes = Vec::new();
        while !bytes.ends_with(b"\r\n\r\n") {
            assert!(bytes.len() < 8192);
            bytes.push(socket.read_u8().await.unwrap());
        }
        String::from_utf8(bytes).unwrap()
    }

    #[tokio::test]
    async fn recognition_only_websocket_enforces_its_explicit_incoming_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (socket, _) = listener.accept().await.unwrap();
            let mut socket = tokio_tungstenite::accept_async(socket).await.unwrap();
            socket
                .send(tokio_tungstenite::tungstenite::Message::Text(
                    "x".repeat(257).into(),
                ))
                .await
                .unwrap();
        });
        let (mut socket, _) = websocket_with_message_limit(
            format!("ws://{address}/asr").into_client_request().unwrap(),
            256,
        )
        .await
        .unwrap();
        assert_eq!(socket.get_config().max_message_size, Some(256));
        assert_eq!(socket.get_config().max_frame_size, Some(256));
        assert!(matches!(socket.next().await, Some(Err(Error::Capacity(_)))));
        server.await.unwrap();
    }

    #[tokio::test]
    async fn direct_http_and_websocket_reach_the_explicit_loopback_origin() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            // An origin-form request line proves no proxy absolute-form was used.
            assert!(read_header(&mut socket)
                .await
                .starts_with("GET /path HTTP/1.1"));
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .await
                .unwrap();
            let (socket, _) = listener.accept().await.unwrap();
            let mut websocket = tokio_tungstenite::accept_async(socket).await.unwrap();
            assert_ordered_frames(&mut websocket).await;
        });
        let endpoint = url::Url::parse(&format!("http://{address}/path")).unwrap();
        assert_eq!(
            http_client_builder()
                .build()
                .unwrap()
                .get(endpoint)
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap(),
            "ok"
        );
        let (socket, _) = websocket(
            format!("ws://{address}/live")
                .into_client_request()
                .unwrap(),
        )
        .await
        .unwrap();
        assert_low_latency_frame_exchange(socket).await;
        server.await.unwrap();
    }

    #[tokio::test]
    async fn redirects_are_returned_instead_of_followed() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            read_header(&mut socket).await;
            socket
                .write_all(
                    b"HTTP/1.1 307 Temporary Redirect\r\nLocation: http://fixture.invalid/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await
                .unwrap();
        });
        let response = http_client_builder()
            .build()
            .unwrap()
            .post(format!("http://{address}/translate"))
            .header("authorization", "Bearer synthetic")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::TEMPORARY_REDIRECT);
        server.await.unwrap();
    }
}
