//! A tiny local HTTP/CONNECT proxy.
//!
//! The webview is pointed at this proxy, so filtering applies to *sub-resources*
//! too (not just top-level navigations). HTTPS is tunnelled after inspecting the
//! CONNECT host, which is enough for host-based ad/tracker blocking without
//! having to MITM TLS.

use std::net::SocketAddr;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use url::Url;

use crate::filter::should_block;
use crate::state::ArcRwSettings;

pub async fn start_proxy(settings: ArcRwSettings) -> std::io::Result<SocketAddr> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let settings = settings.clone();
                    tokio::spawn(async move {
                        let _ = handle_client(stream, settings).await;
                    });
                }
                Err(err) => eprintln!("[hush-proxy] accept error: {err}"),
            }
        }
    });

    Ok(addr)
}

async fn read_head(stream: &mut TcpStream) -> std::io::Result<(Vec<u8>, String)> {
    let mut buf = Vec::with_capacity(4096);
    let mut one = [0u8; 1];
    while buf.len() < 65536 {
        stream.read_exact(&mut one).await?;
        buf.push(one[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buf).into_owned();
    Ok((buf, text))
}

async fn deny(client: &mut TcpStream, code: &str) {
    let body = format!(
        "HTTP/1.1 {code}\r\nContent-Length: 0\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
    let _ = client.write_all(body.as_bytes()).await;
    let _ = client.flush().await;
}

fn authority_host(authority: &str) -> String {
    let without_user = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    if let Some(inner) = without_user.strip_prefix('[') {
        return inner.split(']').next().unwrap_or(inner).to_ascii_lowercase();
    }
    without_user
        .rsplit_once(':')
        .map(|(h, _)| h)
        .unwrap_or(without_user)
        .to_ascii_lowercase()
}

async fn tunnel(mut client: TcpStream, mut upstream: TcpStream) {
    let (mut cr, mut cw) = client.split();
    let (mut ur, mut uw) = upstream.split();
    let _ = tokio::try_join!(
        tokio::io::copy(&mut cr, &mut uw),
        tokio::io::copy(&mut ur, &mut cw)
    );
}

async fn handle_client(mut client: TcpStream, settings: ArcRwSettings) -> std::io::Result<()> {
    let (raw, head) = read_head(&mut client).await?;
    let first = head.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("").to_ascii_uppercase();
    let target = parts.next().unwrap_or("");
    if target.is_empty() {
        return Ok(());
    }

    let config = { settings.read().await.clone() };

    if method == "CONNECT" {
        let host = authority_host(target);
        if should_block(&host, &config) {
            deny(&mut client, "403 Forbidden").await;
            return Ok(());
        }
        let address = if target.contains(':') {
            target.to_string()
        } else {
            format!("{target}:443")
        };
        let upstream = match TcpStream::connect(&address).await {
            Ok(s) => s,
            Err(_) => {
                deny(&mut client, "502 Bad Gateway").await;
                return Ok(());
            }
        };
        client
            .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .await?;
        client.flush().await?;
        tunnel(client, upstream).await;
        return Ok(());
    }

    // Plain HTTP: the request target is an absolute URI when a proxy is used.
    let parsed = Url::parse(target).ok();
    let host = parsed
        .as_ref()
        .and_then(|u| u.host_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if host.is_empty() || should_block(&host, &config) {
        deny(&mut client, "204 No Content").await;
        return Ok(());
    }
    let port = parsed.as_ref().and_then(|u| u.port()).unwrap_or(80);
    let address = format!("{host}:{port}");
    let mut upstream = match TcpStream::connect(&address).await {
        Ok(s) => s,
        Err(_) => {
            deny(&mut client, "502 Bad Gateway").await;
            return Ok(());
        }
    };
    upstream.write_all(&raw).await?;
    upstream.flush().await?;
    tunnel(client, upstream).await;
    Ok(())
}
