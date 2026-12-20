//! A request on the dedicated Draftline daemon endpoint.
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use crate::mcp::{MAX_FRAME_BYTES, MAX_RESPONSE_BYTES, Request, Response, socket_path};

pub fn exchange_mcp(request: Request) -> io::Result<Response> {
    let path = socket_path().ok_or_else(|| io::Error::other("missing runtime directory"))?;
    let mut stream = UnixStream::connect(path)?;
    super::stream::check_peer(&stream)?;
    let (timeout, max_response) = if matches!(request, Request::OpenImage { .. }) {
        (
            Duration::from_secs(22),
            crate::mcp::MAX_IMAGE_RESPONSE_BYTES,
        )
    } else {
        (Duration::from_secs(1), MAX_RESPONSE_BYTES)
    };
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(Duration::from_secs(1)))?;

    let mut bytes = serde_json::to_vec(&request)?;
    if bytes.len() >= MAX_FRAME_BYTES {
        return Err(io::Error::other("MCP request too large"));
    }
    bytes.push(b'\n');
    stream.write_all(&bytes)?;

    let mut response = Vec::new();
    BufReader::new(stream.take((max_response + 1) as u64)).read_until(b'\n', &mut response)?;
    if !response.ends_with(b"\n") || response.len() > max_response {
        return Err(io::Error::other("invalid MCP response frame"));
    }
    Ok(serde_json::from_slice(&response)?)
}
