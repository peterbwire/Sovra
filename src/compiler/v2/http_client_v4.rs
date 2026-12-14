//! Bounded HTTP/1.1 response parsing for explicit GET and HEAD clients.
use super::http_request_v4::{line, token};
use super::{HttpRequestError, HttpRequestLimits};

/// Validated response metadata borrowing the caller's wire buffer.
#[derive(Debug)]
pub struct HttpClientHead<'a> {
    /// Three-digit final response status.
    pub status: u16,
    /// Source-order fields with trimmed values.
    pub headers: Vec<(&'a str, &'a [u8])>,
    /// First body byte offset.
    pub body_offset: usize,
    /// Received body length; zero for bodyless statuses regardless of metadata.
    pub body_length: usize,
}
fn fail(code: &'static str, offset: usize) -> HttpRequestError {
    HttpRequestError {
        code,
        offset,
        message: "HTTP client response head refused",
    }
}
/// Parse a final GET response head. None means incomplete input.
/// Body-bearing responses require one Content-Length. Status 204 forbids it;
/// status 304 permits it as metadata only. Transfer encoding and upgrades refuse.
/// Informational input is handled separately by the incremental reader.
pub fn parse_http_client_head(
    input: &[u8],
    eof: bool,
    limits: HttpRequestLimits,
) -> Result<Option<HttpClientHead<'_>>, HttpRequestError> {
    parse_client_head(input, eof, limits, false, false, false)
        .map(|parsed| parsed.map(|(head, _)| head))
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClientFraming {
    Fixed,
    Chunked,
    Close,
}
fn parse_client_head(
    input: &[u8],
    eof: bool,
    limits: HttpRequestLimits,
    informational: bool,
    head_request: bool,
    allow_streaming: bool,
) -> Result<Option<(HttpClientHead<'_>, ClientFraming)>, HttpRequestError> {
    limits.validate()?;
    let mut work = limits.work;
    let missing = || {
        if eof {
            Err(fail("truncated", input.len()))
        } else {
            Ok(None)
        }
    };
    let Some((status_line, mut offset)) = line(input, 0, limits, &mut work)? else {
        return missing();
    };
    if status_line.len() < 13
        || &status_line[..9] != b"HTTP/1.1 "
        || !status_line[9..12].iter().all(u8::is_ascii_digit)
        || status_line[12] != b' '
        || status_line[13..]
            .iter()
            .any(|b| *b < 32 && *b != b'\t' || *b == 127)
    {
        return Err(fail("syntax", 0));
    }
    let status = u16::from(status_line[9] - b'0') * 100
        + u16::from(status_line[10] - b'0') * 10
        + u16::from(status_line[11] - b'0');
    if !(100..=599).contains(&status) || status == 101 || (status < 200 && !informational) {
        return Err(fail("unsupported", 9));
    }
    let mut headers = Vec::new();
    let mut length = None;
    let mut chunked = false;
    loop {
        let start = offset;
        let Some((field, next)) = line(input, offset, limits, &mut work)? else {
            return missing();
        };
        offset = next;
        if field.is_empty() {
            break;
        }
        if headers.len() >= limits.headers {
            return Err(fail("limit", start));
        }
        work = work
            .checked_sub(field.len())
            .ok_or_else(|| fail("limit", start))?;
        let colon = field
            .iter()
            .position(|b| *b == b':')
            .ok_or_else(|| fail("syntax", start))?;
        if colon == 0 || !field[..colon].iter().all(|b| token(*b)) {
            return Err(fail("syntax", start));
        }
        let name = std::str::from_utf8(&field[..colon]).map_err(|_| fail("syntax", start))?;
        let raw = &field[colon + 1..];
        if raw.iter().any(|b| *b < 32 && *b != b'\t' || *b == 127) {
            return Err(fail("syntax", start + colon + 1));
        }
        let begin = raw
            .iter()
            .position(|b| !matches!(b, b' ' | b'\t'))
            .unwrap_or(raw.len());
        let end = raw
            .iter()
            .rposition(|b| !matches!(b, b' ' | b'\t'))
            .map_or(begin, |i| i + 1);
        let value = &raw[begin..end];
        if name.eq_ignore_ascii_case("transfer-encoding") {
            if !allow_streaming
                || head_request
                || status < 200
                || matches!(status, 204 | 205 | 304)
                || !value.eq_ignore_ascii_case(b"chunked")
            {
                return Err(fail("unsupported", start));
            }
            if chunked || length.is_some() {
                return Err(fail("framing", start));
            }
            chunked = true;
        }
        if name.eq_ignore_ascii_case("content-length") {
            if status < 200 || status == 204 || chunked {
                return Err(fail("framing", start));
            }
            if length.is_some() || value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
                return Err(fail("framing", start));
            }
            let mut n = 0usize;
            for b in value {
                n = n
                    .checked_mul(10)
                    .and_then(|n| n.checked_add(usize::from(*b - b'0')))
                    .ok_or_else(|| fail("framing", start))?;
            }
            if status == 205 && n != 0 {
                return Err(fail("framing", start));
            }
            if !head_request && status != 304 && n > limits.body_bytes {
                return Err(fail("limit", start));
            }
            length = Some(n);
        }
        headers.try_reserve(1).map_err(|_| fail("limit", start))?;
        headers.push((name, value));
    }
    let close_delimited = allow_streaming
        && !chunked
        && length.is_none()
        && !head_request
        && status >= 200
        && !matches!(status, 204 | 205 | 304);
    let body_length = if close_delimited
        || chunked
        || head_request
        || status < 200
        || matches!(status, 204 | 304)
    {
        0
    } else {
        length.ok_or_else(|| fail("framing", offset))?
    };
    Ok(Some((
        HttpClientHead {
            status,
            headers,
            body_offset: offset,
            body_length,
        },
        if chunked {
            ClientFraming::Chunked
        } else if close_delimited {
            ClientFraming::Close
        } else {
            ClientFraming::Fixed
        },
    )))
}

/// One complete fixed-length response borrowing the original binary body.
#[derive(Debug)]
pub struct HttpClientResponse<'a> {
    head: HttpClientHead<'a>,
    body: &'a [u8],
}
impl<'a> HttpClientResponse<'a> {
    /// Validated status and headers.
    pub fn head(&self) -> &HttpClientHead<'a> {
        &self.head
    }
    /// Exact binary body, including any NUL or non-UTF-8 bytes.
    pub fn body(&self) -> &'a [u8] {
        self.body
    }
}
/// Validate exactly one fixed-length final GET response.
/// Completion uses Content-Length or status-specific bodyless framing, without EOF.
/// Extra bytes refuse. A socket caller must enforce its cumulative exchange
/// deadline and work budget across repeated invocations.
pub fn parse_http_client_response(
    input: &[u8],
    eof: bool,
    limits: HttpRequestLimits,
) -> Result<Option<HttpClientResponse<'_>>, HttpRequestError> {
    parse_client_response(input, eof, limits, false)
}
fn parse_client_response(
    input: &[u8],
    eof: bool,
    limits: HttpRequestLimits,
    head_request: bool,
) -> Result<Option<HttpClientResponse<'_>>, HttpRequestError> {
    let Some((head, _)) = parse_client_head(input, eof, limits, false, head_request, false)? else {
        return Ok(None);
    };
    let end = head
        .body_offset
        .checked_add(head.body_length)
        .ok_or_else(|| fail("limit", head.body_offset))?;
    if input.len() > end {
        return Err(fail("framing", end));
    }
    if input.len() < end {
        return if eof {
            Err(fail("truncated", input.len()))
        } else {
            Ok(None)
        };
    }
    let body = &input[head.body_offset..end];
    Ok(Some(HttpClientResponse { head, body }))
}

/// Incremental single-response storage with cumulative input and validation budgets.
#[derive(Debug)]
pub struct HttpClientBuffer {
    bytes: Vec<u8>,
    limits: HttpRequestLimits,
    work: usize,
    complete: bool,
    scan: usize,
    head_start: usize,
    informational: usize,
    head_request: bool,
    end: Option<usize>,
    close_offset: Option<usize>,
    discard_trailers: bool,
    chunked: Option<super::HttpChunkedDecoder>,
    chunk_offset: usize,
    chunk_wire: usize,
    failure: Option<HttpRequestError>,
}
impl HttpClientBuffer {
    /// Create an empty accumulator with lowerable limits.
    pub fn new(limits: HttpRequestLimits) -> Result<Self, HttpRequestError> {
        limits.validate()?;
        Ok(Self {
            bytes: Vec::new(),
            limits,
            work: limits.work,
            complete: false,
            scan: 0,
            head_start: 0,
            informational: 0,
            head_request: false,
            end: None,
            close_offset: None,
            discard_trailers: false,
            chunked: None,
            chunk_offset: 0,
            chunk_wire: 0,
            failure: None,
        })
    }
    /// Explicitly validate and discard bounded GET trailers; no integrity verification.
    pub fn with_discarded_trailers(limits: HttpRequestLimits) -> Result<Self, HttpRequestError> {
        let mut buffer = Self::new(limits)?;
        buffer.discard_trailers = true;
        Ok(buffer)
    }
    /// Create an accumulator for a HEAD request, whose response has no body.
    /// The caller must ensure that the actual request method was HEAD.
    pub fn for_head(limits: HttpRequestLimits) -> Result<Self, HttpRequestError> {
        let mut buffer = Self::new(limits)?;
        buffer.head_request = true;
        Ok(buffer)
    }
    /// Append one fragment and validate the accumulated response.
    /// Failures are sticky. Close-delimited responses complete only at EOF.
    pub fn feed(&mut self, bytes: &[u8], eof: bool) -> Result<bool, HttpRequestError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let result = self.append(bytes, eof);
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }
    fn append(&mut self, bytes: &[u8], eof: bool) -> Result<bool, HttpRequestError> {
        if self.complete {
            return Err(fail("input", self.bytes.len()));
        }
        if self.chunked.is_some() {
            self.work = self
                .work
                .checked_sub(bytes.len() + 1)
                .ok_or_else(|| fail("limit", self.chunk_offset + self.chunk_wire))?;
            return self.feed_chunks(bytes, eof);
        }
        let size = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .ok_or_else(|| fail("limit", self.bytes.len()))?;
        if let Some(offset) = self.close_offset {
            if size - offset > self.limits.body_bytes {
                return Err(fail("limit", offset + self.limits.body_bytes));
            }
        }
        if size > self.limits.head_bytes + self.chunk_wire_limit() {
            return Err(fail("limit", self.bytes.len()));
        }
        let cost = bytes
            .len()
            .checked_add(1)
            .ok_or_else(|| fail("limit", self.bytes.len()))?;
        self.work = self
            .work
            .checked_sub(cost)
            .ok_or_else(|| fail("limit", self.bytes.len()))?;
        self.bytes
            .try_reserve(bytes.len())
            .map_err(|_| fail("limit", self.bytes.len()))?;
        self.bytes.extend_from_slice(bytes);
        if self.end.is_none() {
            while self.scan + 4 <= self.bytes.len() {
                if self.scan + 4 > self.limits.head_bytes {
                    return Err(fail("limit", self.scan));
                }
                if &self.bytes[self.scan..self.scan + 4] == b"\r\n\r\n" {
                    let head_size = self.scan + 4;
                    self.work = self
                        .work
                        .checked_sub(
                            (head_size - self.head_start)
                                .checked_mul(3)
                                .ok_or_else(|| fail("limit", 0))?,
                        )
                        .ok_or_else(|| fail("limit", 0))?;
                    let (head, framing) = parse_client_head(
                        &self.bytes[self.head_start..head_size],
                        true,
                        self.limits,
                        true,
                        self.head_request,
                        true,
                    )
                    .map_err(|mut error| {
                        error.offset += self.head_start;
                        error
                    })?
                    .ok_or_else(|| fail("truncated", head_size))?;
                    if head.status < 200 {
                        self.informational += 1;
                        if self.informational > 8 {
                            return Err(fail("limit", self.head_start));
                        }
                        self.head_start = head_size;
                        self.scan = head_size;
                        continue;
                    }
                    if self.discard_trailers {
                        let mut declared = false;
                        for (name, value) in &head.headers {
                            if !name.eq_ignore_ascii_case("trailer") {
                                continue;
                            }
                            if declared {
                                return Err(fail("framing", self.head_start));
                            }
                            declared = true;
                            if framing != ClientFraming::Chunked {
                                return Err(fail("unsupported", self.head_start));
                            }
                            self.work = self
                                .work
                                .checked_sub(value.len() * 32)
                                .ok_or_else(|| fail("limit", self.head_start))?;
                            for (index, name) in value.split(|b| *b == b',').enumerate() {
                                if index >= self.limits.headers {
                                    return Err(fail("limit", self.head_start));
                                }
                                let start = name
                                    .iter()
                                    .position(|b| !matches!(b, b' ' | b'\t'))
                                    .unwrap_or(name.len());
                                let end = name
                                    .iter()
                                    .rposition(|b| !matches!(b, b' ' | b'\t'))
                                    .map_or(start, |i| i + 1);
                                let name = &name[start..end];
                                if name.is_empty() || !name.iter().all(|b| token(*b)) {
                                    return Err(fail("syntax", self.head_start));
                                }
                                if !super::http_chunked_v4::trailer_name_allowed(name) {
                                    return Err(fail("unsupported", self.head_start));
                                }
                            }
                        }
                    }
                    if framing == ClientFraming::Chunked {
                        self.chunk_offset = head_size;
                        let chunk_limits = super::HttpChunkedLimits {
                            wire_bytes: self.chunk_wire_limit(),
                            body_bytes: self.limits.body_bytes,
                            line_bytes: self.limits.line_bytes,
                            work: self.work,
                            ..super::HttpChunkedLimits::DEFAULT
                        };
                        self.chunked = Some(if self.discard_trailers {
                            super::HttpChunkedDecoder::with_discarded_trailers(
                                chunk_limits,
                                super::HttpTrailerLimits {
                                    bytes: self.limits.head_bytes,
                                    line_bytes: self.limits.line_bytes,
                                    fields: self.limits.headers,
                                },
                            )?
                        } else {
                            super::HttpChunkedDecoder::new(chunk_limits)?
                        });
                        let decoder = self.chunked.as_mut().unwrap();
                        self.chunk_wire = self.bytes.len() - head_size;
                        self.complete = decoder
                            .feed_budgeted(&self.bytes[head_size..], &mut self.work)
                            .map_err(|mut error| {
                                error.offset += head_size;
                                error
                            })?;
                        self.bytes.truncate(head_size);
                        if eof && !self.complete {
                            return Err(fail("truncated", head_size + self.chunk_wire));
                        }
                        return Ok(self.complete);
                    }
                    if framing == ClientFraming::Close {
                        self.close_offset = Some(head_size);
                    }
                    self.end = Some(self.head_start + head.body_offset + head.body_length);
                    break;
                }
                self.scan += 1;
            }
            if self.end.is_none() && self.bytes.len() >= self.limits.head_bytes {
                return Err(fail("limit", self.bytes.len()));
            }
        }
        if let Some(offset) = self.close_offset {
            if size - offset > self.limits.body_bytes {
                return Err(fail("limit", offset + self.limits.body_bytes));
            }
            self.complete = eof;
            return Ok(self.complete);
        }
        if let Some(end) = self.end {
            if size > end {
                return Err(fail("framing", end));
            }
            self.complete = size == end;
        }
        if eof && !self.complete {
            return Err(fail("truncated", size));
        }
        Ok(self.complete)
    }
    fn chunk_wire_limit(&self) -> usize {
        super::HttpChunkedLimits::DEFAULT
            .wire_bytes
            .min(self.limits.body_bytes * 2 + self.limits.head_bytes)
    }
    fn feed_chunks(&mut self, bytes: &[u8], eof: bool) -> Result<bool, HttpRequestError> {
        let decoder = self.chunked.as_mut().unwrap();
        self.complete = decoder
            .feed_budgeted(bytes, &mut self.work)
            .map_err(|mut error| {
                error.offset += self.chunk_offset;
                error
            })?;
        self.chunk_wire += bytes.len();
        if eof && !self.complete {
            return Err(fail("truncated", self.chunk_offset + self.chunk_wire));
        }
        Ok(self.complete)
    }
    /// Borrow the completed validated response; failed/incomplete buffers yield no value.
    pub fn response(&self) -> Result<Option<HttpClientResponse<'_>>, HttpRequestError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if !self.complete {
            return Ok(None);
        }
        if let Some(offset) = self.close_offset {
            let (mut head, _) = parse_client_head(
                &self.bytes[self.head_start..offset],
                true,
                self.limits,
                false,
                self.head_request,
                true,
            )
            .map_err(|mut error| {
                error.offset += self.head_start;
                error
            })?
            .ok_or_else(|| fail("truncated", offset))?;
            let body = &self.bytes[offset..];
            head.body_length = body.len();
            return Ok(Some(HttpClientResponse { head, body }));
        }
        if let Some(decoder) = &self.chunked {
            let (mut head, _) = parse_client_head(
                &self.bytes[self.head_start..],
                true,
                self.limits,
                false,
                self.head_request,
                true,
            )
            .map_err(|mut error| {
                error.offset += self.head_start;
                error
            })?
            .ok_or_else(|| fail("truncated", self.bytes.len()))?;
            let body = decoder
                .completed_body()
                .ok_or_else(|| fail("truncated", self.chunk_offset))?;
            head.body_length = body.len();
            return Ok(Some(HttpClientResponse { head, body }));
        }
        parse_client_response(
            &self.bytes[self.head_start..],
            true,
            self.limits,
            self.head_request,
        )
        .map_err(|mut error| {
            error.offset += self.head_start;
            error
        })
    }
}

/// Owned, poll-driven response read with one non-extensible deadline.
#[derive(Debug)]
pub struct HttpClientReader {
    stream: Option<super::LoopbackStream>,
    buffer: HttpClientBuffer,
    deadline: std::time::Instant,
    request: Vec<u8>,
    written: usize,
}
impl HttpClientReader {
    /// Transfer a stream after sending a request. Invalid limits release its owner.
    pub fn new(
        stream: super::LoopbackStream,
        limits: HttpRequestLimits,
        milliseconds: u64,
    ) -> Result<Self, super::HostError> {
        if milliseconds > 30000 {
            return Err(super::HostError {
                code: "policy",
                message: "response deadline exceeds ceiling".into(),
            });
        }
        let buffer = HttpClientBuffer::new(limits).map_err(|e| super::HostError {
            code: e.code,
            message: e.message.into(),
        })?;
        Ok(Self {
            stream: Some(stream),
            buffer,
            deadline: std::time::Instant::now() + std::time::Duration::from_millis(milliseconds),
            request: Vec::new(),
            written: 0,
        })
    }
    pub(super) fn with_request(
        stream: super::LoopbackStream,
        limits: HttpRequestLimits,
        deadline: std::time::Instant,
        request: Vec<u8>,
        head_request: bool,
        discard_trailers: bool,
    ) -> Result<Self, super::HostError> {
        let mut reader = Self::new(stream, limits, 0)?;
        reader.deadline = deadline;
        reader.request = request;
        reader.buffer.head_request = head_request;
        reader.buffer.discard_trailers = discard_trailers;
        Ok(reader)
    }
    /// Attempt one nonblocking read. Terminal outcomes release the stream even
    /// when cancellation arrives after the syscall and before publication.
    pub fn poll<E>(
        &mut self,
        mut checkpoint: impl FnMut() -> Result<(), E>,
    ) -> Result<Result<bool, super::HostError>, E> {
        let result = self.poll_inner(&mut checkpoint);
        if !matches!(result, Ok(Ok(false))) {
            self.stream.take();
        }
        result
    }
    fn poll_inner<E>(
        &mut self,
        checkpoint: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<Result<bool, super::HostError>, E> {
        checkpoint()?;
        let Some(stream) = &mut self.stream else {
            return Ok(Err(super::HostError {
                code: "input",
                message: "response reader already finished".into(),
            }));
        };
        if std::time::Instant::now() >= self.deadline {
            return Ok(Err(super::HostError {
                code: "timeout",
                message: "response deadline exceeded".into(),
            }));
        }
        if self.written < self.request.len() {
            let end = self
                .request
                .len()
                .min(self.written + stream.read_limit().clamp(1, 4096));
            let result = stream.try_write(&self.request[self.written..end], &mut *checkpoint)?;
            checkpoint()?;
            if std::time::Instant::now() >= self.deadline {
                return Ok(Err(super::HostError {
                    code: "timeout",
                    message: "client exchange deadline exceeded".into(),
                }));
            }
            return Ok(result.map(|count| {
                self.written += count.unwrap_or(0);
                if self.written == self.request.len() {
                    self.request.clear();
                    self.written = 0;
                }
                false
            }));
        }
        let result = stream.try_read(stream.read_limit().clamp(1, 4096), &mut *checkpoint)?;
        checkpoint()?;
        if std::time::Instant::now() >= self.deadline {
            return Ok(Err(super::HostError {
                code: "timeout",
                message: "response deadline exceeded".into(),
            }));
        }
        Ok(match result {
            Err(e) => Err(e),
            Ok(None) => Ok(false),
            Ok(Some(super::NetworkRead::Data(bytes))) => {
                self.buffer
                    .feed(&bytes, false)
                    .map_err(|e| super::HostError {
                        code: e.code,
                        message: e.message.into(),
                    })
            }
            Ok(Some(super::NetworkRead::Eof)) => {
                self.buffer.feed(&[], true).map_err(|e| super::HostError {
                    code: e.code,
                    message: e.message.into(),
                })
            }
        })
    }
    /// Borrow a fully validated response, if available.
    pub fn response(&self) -> Result<Option<HttpClientResponse<'_>>, HttpRequestError> {
        self.buffer.response()
    }
}

// Construct a closed set of origin-form methods with host-owned body framing.
#[derive(Debug, Default)]
pub(super) struct ClientRequestHeaders<'a> {
    pub accept: Option<&'a str>,
    pub origin: Option<&'a str>,
}

pub(super) fn client_request(
    port: u16,
    target: &str,
    maximum: usize,
    method: &str,
    body: Option<&[u8]>,
    content_type: &str,
    headers: ClientRequestHeaders<'_>,
) -> Result<Vec<u8>, super::HostError> {
    if port == 0 {
        return Err(super::HostError {
            code: "input",
            message: "bounded origin-form client target required".into(),
        });
    }
    client_request_to(
        &format!("127.0.0.1:{port}"),
        target,
        maximum,
        method,
        body,
        content_type,
        headers,
    )
}

pub(super) fn tls_get_request(
    grant: &super::TlsClientGrant,
    target: &str,
    maximum: usize,
) -> Result<Vec<u8>, super::HostError> {
    client_request_to(
        &format!("{}:{}", grant.server_name(), grant.port()),
        target,
        maximum,
        "GET",
        None,
        "application/octet-stream",
        ClientRequestHeaders {
            accept: None,
            origin: None,
        },
    )
}

fn client_request_to(
    authority: &str,
    target: &str,
    maximum: usize,
    method: &str,
    body: Option<&[u8]>,
    content_type: &str,
    headers: ClientRequestHeaders<'_>,
) -> Result<Vec<u8>, super::HostError> {
    if !matches!(
        (method, body.is_some()),
        ("GET" | "HEAD" | "DELETE" | "OPTIONS", false) | ("POST" | "PUT" | "PATCH", true)
    ) {
        return Err(super::HostError {
            code: "input",
            message: "supported client method/body combination required".into(),
        });
    }
    if !matches!(
        content_type,
        "application/octet-stream" | "application/json" | "text/plain; charset=utf-8"
    ) {
        return Err(super::HostError {
            code: "input",
            message: "supported request content type required".into(),
        });
    }
    if content_type == "text/plain; charset=utf-8"
        && body.is_some_and(|bytes| std::str::from_utf8(bytes).is_err())
    {
        return Err(super::HostError {
            code: "input",
            message: "UTF-8 text request body required".into(),
        });
    }
    let ClientRequestHeaders { accept, origin } = headers;
    if origin.is_some_and(|value| !super::http_access_v4::valid_origin(value.as_bytes())) {
        return Err(super::HostError {
            code: "input",
            message: "bounded serialized Origin required".into(),
        });
    }
    if accept.is_some_and(|value| {
        !matches!(
            value,
            "application/json" | "application/octet-stream" | "text/plain"
        )
    }) {
        return Err(super::HostError {
            code: "input",
            message: "supported Accept value required".into(),
        });
    }
    if !target.starts_with('/')
        || target.starts_with("//")
        || target.len() > 8192
        || target
            .bytes()
            .any(|b| !(0x21..=0x7e).contains(&b) || b == b'#')
    {
        return Err(super::HostError {
            code: "input",
            message: "bounded origin-form client target required".into(),
        });
    }
    let framing = body
        .map(|body| {
            format!(
                "Content-Length: {}\r\nContent-Type: {content_type}\r\n",
                body.len()
            )
        })
        .unwrap_or_default();
    let accept_line = accept
        .map(|value| format!("Accept: {value}\r\n"))
        .unwrap_or_default();
    let origin_line = origin
        .map(|value| format!("Origin: {value}\r\n"))
        .unwrap_or_default();
    let suffix = format!(
        " HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n{accept_line}{origin_line}{framing}\r\n"
    );
    let length = method.len() + 1 + target.len() + suffix.len();
    if length > maximum {
        return Err(super::HostError {
            code: "limit",
            message: "client request head limit exceeded".into(),
        });
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length + body.map_or(0, <[u8]>::len))
        .map_err(|_| super::HostError {
            code: "limit",
            message: "client request allocation refused".into(),
        })?;
    bytes.extend_from_slice(method.as_bytes());
    bytes.push(b' ');
    bytes.extend_from_slice(target.as_bytes());
    bytes.extend_from_slice(suffix.as_bytes());
    if let Some(body) = body {
        bytes.extend_from_slice(body);
    }
    Ok(bytes)
}
