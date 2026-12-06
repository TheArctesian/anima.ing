use bytes::Bytes;
use daemon_core::wire::DaemonToken;
use http_body_util::Empty;
use hyper_util::rt::TokioIo;
use reqwest::Url;
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{
        handshake::{client::generate_key, derive_accept_key},
        http::{
            HeaderMap, HeaderName, HeaderValue, Request, StatusCode, Version,
            header::{
                AUTHORIZATION, CONNECTION, HOST, SEC_WEBSOCKET_ACCEPT, SEC_WEBSOCKET_EXTENSIONS,
                SEC_WEBSOCKET_KEY, SEC_WEBSOCKET_PROTOCOL, SEC_WEBSOCKET_VERSION, UPGRADE,
            },
        },
        protocol::{Role, WebSocketConfig},
    },
};
use zeroize::Zeroizing;

use super::{DeviceScreenSocketError as Error, SocketIo, Stream};
use crate::hub::{
    HubClient,
    answer::Cause,
    unix::{Connection, Local},
};

const HEADER_BYTES: usize = 16 * 1024;

pub(in crate::hub::work) struct Endpoint {
    pub(in crate::hub::work) url: Url,
    pub(in crate::hub::work) protocol: &'static str,
    pub(in crate::hub::work) config: WebSocketConfig,
}

pub(in crate::hub::work) async fn open(
    hub: &HubClient,
    token: &DaemonToken,
    endpoint: Endpoint,
) -> Result<Stream, Error> {
    let authorization = bearer(token)?;
    if let Some(local) = &hub.local {
        open_link(local, endpoint, authorization).await
    } else {
        let url = &endpoint.url;
        if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
            return Err(Error::Protocol);
        }
        open_https(hub, endpoint, authorization).await
    }
}

async fn open_https(
    hub: &HubClient,
    Endpoint {
        url,
        protocol,
        config,
    }: Endpoint,
    authorization: HeaderValue,
) -> Result<Stream, Error> {
    let key = generate_key();
    let response = hub
        .http
        .get(url)
        .version(Version::HTTP_11)
        .headers(request_headers(authorization, &key, protocol)?)
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                Error::Timeout
            } else {
                Error::Network
            }
        })?;
    verify(
        (response.status(), response.version()),
        response.headers(),
        key.as_bytes(),
        protocol,
    )?;
    let stream: Box<dyn SocketIo> = Box::new(response.upgrade().await.map_err(|_| Error::Network)?);
    Ok(WebSocketStream::from_raw_socket(stream, Role::Client, Some(config)).await)
}

async fn open_link(
    local: &Local,
    Endpoint {
        url,
        protocol,
        config,
    }: Endpoint,
    authorization: HeaderValue,
) -> Result<Stream, Error> {
    let stream = local.connect().await.map_err(|cause| match cause {
        Cause::NotTheLink => Error::Peer,
        Cause::Timeout => Error::Timeout,
        _ => Error::Network,
    })?;
    // Tungstenite's HTTP handshake traces the serialized request at TRACE.
    let (mut sender, connection) = hyper::client::conn::http1::Builder::new()
        .max_buf_size(HEADER_BYTES)
        .max_headers(48)
        .handshake(TokioIo::new(stream))
        .await
        .map_err(|_| Error::Network)?;
    let _driver = Connection(tokio::spawn(connection.with_upgrades()).abort_handle());
    let key = generate_key();
    let mut path = url.path().to_owned();
    if let Some(query) = url.query() {
        path.push('?');
        path.push_str(query);
    }
    let mut request = Request::get(path)
        .version(Version::HTTP_11)
        .body(Empty::<Bytes>::new())
        .map_err(|_| Error::Protocol)?;
    *request.headers_mut() = request_headers(authorization, &key, protocol)?;
    request
        .headers_mut()
        .insert(HOST, HeaderValue::from_static("127.0.0.1"));
    let response = sender
        .send_request(request)
        .await
        .map_err(|_| Error::Network)?;
    verify(
        (response.status(), response.version()),
        response.headers(),
        key.as_bytes(),
        protocol,
    )?;
    let upgraded = hyper::upgrade::on(response)
        .await
        .map_err(|_| Error::Network)?;
    let stream: Box<dyn SocketIo> = Box::new(TokioIo::new(upgraded));
    Ok(WebSocketStream::from_raw_socket(stream, Role::Client, Some(config)).await)
}

fn request_headers(
    authorization: HeaderValue,
    key: &str,
    protocol: &'static str,
) -> Result<HeaderMap, Error> {
    let mut headers = HeaderMap::with_capacity(7);
    headers.insert(AUTHORIZATION, authorization);
    headers.insert(CONNECTION, HeaderValue::from_static("Upgrade"));
    headers.insert(UPGRADE, HeaderValue::from_static("websocket"));
    headers.insert(SEC_WEBSOCKET_VERSION, HeaderValue::from_static("13"));
    headers.insert(
        SEC_WEBSOCKET_KEY,
        HeaderValue::from_str(key).map_err(|_| Error::Protocol)?,
    );
    headers.insert(SEC_WEBSOCKET_PROTOCOL, HeaderValue::from_static(protocol));
    Ok(headers)
}

fn bearer(token: &DaemonToken) -> Result<HeaderValue, Error> {
    let value = Zeroizing::new(format!("Bearer {}", token.expose()));
    let mut header = HeaderValue::from_str(&value).map_err(|_| Error::Protocol)?;
    header.set_sensitive(true);
    Ok(header)
}

fn verify(
    (status, version): (StatusCode, Version),
    headers: &HeaderMap,
    key: &[u8],
    protocol: &str,
) -> Result<(), Error> {
    if status != StatusCode::SWITCHING_PROTOCOLS {
        return Err(Error::Refused(status.as_u16()));
    }
    let size: usize = headers
        .iter()
        .map(|(name, value)| name.as_str().len() + value.as_bytes().len())
        .sum();
    let upgraded =
        unique(headers, UPGRADE).is_some_and(|value| value.eq_ignore_ascii_case("websocket"));
    let connected = headers
        .get_all(CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .any(|items| {
            items
                .split(',')
                .any(|item| item.trim().eq_ignore_ascii_case("upgrade"))
        });
    if version != Version::HTTP_11
        || size > HEADER_BYTES
        || !upgraded
        || !connected
        || unique(headers, SEC_WEBSOCKET_PROTOCOL) != Some(protocol)
        || unique(headers, SEC_WEBSOCKET_ACCEPT) != Some(derive_accept_key(key).as_str())
        || headers.contains_key(SEC_WEBSOCKET_EXTENSIONS)
    {
        return Err(Error::Protocol);
    }
    Ok(())
}

fn unique(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    let mut values = headers.get_all(name).iter();
    let value = values.next()?.to_str().ok()?;
    values.next().is_none().then_some(value)
}
