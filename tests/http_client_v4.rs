//! Bounded response-head parsing and fragmented wire inputs.
use sovra::compiler::v2::*;
#[test]
fn response_head_survives_every_split_and_preserves_binary_body() {
    let head = b"HTTP/1.1 200 OK\r\ncOnTeNt-LeNgTh: 2\r\nX-Test: value\t\r\n\r\n";
    for end in 0..head.len() {
        assert!(
            parse_http_client_head(&head[..end], false, HttpRequestLimits::DEFAULT)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            parse_http_client_head(&head[..end], true, HttpRequestLimits::DEFAULT)
                .unwrap_err()
                .code,
            "truncated"
        );
    }
    let mut wire = head.to_vec();
    wire.extend_from_slice(&[255, 0]);
    let parsed = parse_http_client_head(&wire, true, HttpRequestLimits::DEFAULT)
        .unwrap()
        .unwrap();
    assert_eq!(parsed.status, 200);
    assert_eq!(parsed.body_length, 2);
    assert_eq!(&wire[parsed.body_offset..], &[255, 0]);
    assert_eq!(parsed.headers[1], ("X-Test", b"value".as_slice()));
}
#[test]
fn ambiguous_and_unsupported_framing_is_rejected() {
    for fields in [
        "Content-Length: 1\r\nContent-Length: 1",
        "Content-Length: -1",
        "Content-Length: 99999999999999999999999999",
        "Transfer-Encoding: chunked",
        " folded: value",
        "Content-Length: 0\r\nBad Header: x",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\n{fields}\r\n\r\n");
        assert!(parse_http_client_head(wire.as_bytes(), true, HttpRequestLimits::DEFAULT).is_err());
    }
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
    assert!(parse_http_client_head(
        wire,
        true,
        HttpRequestLimits {
            work: 0,
            ..HttpRequestLimits::DEFAULT
        }
    )
    .is_err());
    assert!(parse_http_client_head(
        wire,
        true,
        HttpRequestLimits {
            headers: 0,
            ..HttpRequestLimits::DEFAULT
        }
    )
    .is_err());
}

#[test]
fn complete_binary_response_needs_no_eof_and_rejects_truncation_or_trailing_bytes() {
    let head = b"HTTP/1.1 404 Missing\r\nContent-Length: 4\r\n\r\n";
    let mut wire = head.to_vec();
    wire.extend_from_slice(&[0, 255, 195, 169]);
    for end in 0..wire.len() {
        assert!(
            parse_http_client_response(&wire[..end], false, HttpRequestLimits::DEFAULT)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            parse_http_client_response(&wire[..end], true, HttpRequestLimits::DEFAULT)
                .unwrap_err()
                .code,
            "truncated"
        );
    }
    let response = parse_http_client_response(&wire, false, HttpRequestLimits::DEFAULT)
        .unwrap()
        .unwrap();
    assert_eq!(response.head().status, 404);
    assert_eq!(response.body(), &[0, 255, 195, 169]);
    assert_eq!(response.body().as_ptr(), wire[head.len()..].as_ptr());
    wire.push(0);
    let error = parse_http_client_response(&wire, false, HttpRequestLimits::DEFAULT).unwrap_err();
    assert_eq!((error.code, error.offset), ("framing", wire.len() - 1));
    assert!(parse_http_client_response(
        b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n",
        false,
        HttpRequestLimits::DEFAULT
    )
    .unwrap()
    .unwrap()
    .body()
    .is_empty());
}

#[test]
fn response_status_and_exact_limits_remain_explicit() {
    for status in ["100 Continue", "101 Switching Protocols", "600 Invalid"] {
        let wire = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n");
        assert_eq!(
            parse_http_client_head(wire.as_bytes(), true, HttpRequestLimits::DEFAULT)
                .unwrap_err()
                .code,
            "unsupported"
        );
    }
    for status in ["20 OK", "2x0 OK", "200XOK", "200 OK\0"] {
        let wire = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n");
        assert_eq!(
            parse_http_client_head(wire.as_bytes(), true, HttpRequestLimits::DEFAULT)
                .unwrap_err()
                .code,
            "syntax"
        );
    }
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nab";
    let limits = HttpRequestLimits {
        head_bytes: wire.len() - 2,
        line_bytes: 17,
        headers: 1,
        body_bytes: 2,
        ..HttpRequestLimits::DEFAULT
    };
    assert_eq!(
        parse_http_client_response(wire, false, limits)
            .unwrap()
            .unwrap()
            .body(),
        b"ab"
    );
    for limited in [
        HttpRequestLimits {
            head_bytes: limits.head_bytes - 1,
            ..limits
        },
        HttpRequestLimits {
            line_bytes: 16,
            ..limits
        },
        HttpRequestLimits {
            body_bytes: 1,
            ..limits
        },
    ] {
        assert_eq!(
            parse_http_client_response(wire, true, limited)
                .unwrap_err()
                .code,
            "limit"
        );
    }
    let malformed = b"HTTP/1.1 200 OK\r\nBad Header: x\r\nContent-Length: 0\r\n\r\n";
    let error =
        parse_http_client_response(malformed, true, HttpRequestLimits::DEFAULT).unwrap_err();
    assert_eq!((error.code, error.offset), ("syntax", 17));
}

#[test]
fn incremental_response_has_cumulative_and_sticky_limits() {
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nab";
    for split in 0..wire.len() {
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        assert!(!buffer.feed(&wire[..split], false).unwrap());
        assert!(buffer.feed(&wire[split..], false).unwrap());
        assert_eq!(buffer.response().unwrap().unwrap().body(), b"ab");
        assert_eq!(buffer.feed(b"x", false).unwrap_err().code, "input");
        assert!(buffer.response().is_err());
    }
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits {
        work: 2,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert!(!buffer.feed(b"H", false).unwrap());
    let error = buffer.feed(b"T", false).unwrap_err();
    assert_eq!(error.code, "limit");
    assert_eq!(buffer.feed(wire, true).unwrap_err(), error);
}

#[test]
fn response_buffer_handles_bytewise_reads_and_sticky_truncation() {
    let wire = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nab";
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    for (index, byte) in wire.iter().enumerate() {
        assert_eq!(
            buffer.feed(&[*byte], false).unwrap(),
            index + 1 == wire.len()
        );
    }
    assert_eq!(buffer.response().unwrap().unwrap().body(), b"ab");
    let mut short = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    assert!(!short.feed(&wire[..wire.len() - 1], false).unwrap());
    let error = short.feed(&[], true).unwrap_err();
    assert_eq!(error.code, "truncated");
    assert_eq!(short.feed(b"b", false).unwrap_err(), error);
    let mut small = HttpClientBuffer::new(HttpRequestLimits {
        head_bytes: 1,
        body_bytes: 1,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert_eq!(small.feed(wire, false).unwrap_err().code, "limit");
    assert!(small.response().is_err());
}

#[test]
#[cfg(target_os = "linux")]
fn reader_completes_without_eof_and_releases_on_timeout_and_cancel() {
    use std::{
        io::Write,
        net::TcpListener,
        time::{Duration, Instant},
    };
    let peer = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut net = LoopbackNetwork::default();
    net.grant_connect_port(peer.local_addr().unwrap().port())
        .unwrap();
    let connect = || {
        let stream = net
            .connect(peer.local_addr().unwrap().port(), || Ok::<_, ()>(()))
            .unwrap()
            .unwrap();
        let (remote, _) = peer.accept().unwrap();
        (stream, remote)
    };
    let (stream, mut remote) = connect();
    let mut reader = HttpClientReader::new(stream, HttpRequestLimits::DEFAULT, 1000).unwrap();
    remote
        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
        .unwrap();
    let end = Instant::now() + Duration::from_secs(2);
    while !reader.poll(|| Ok::<_, ()>(())).unwrap().unwrap() {
        assert!(Instant::now() < end);
    }
    assert!(reader.response().unwrap().unwrap().body().is_empty());
    assert_eq!(net.usage(), (0, 0));
    let (stream, _remote) = connect();
    let mut reader = HttpClientReader::new(stream, HttpRequestLimits::DEFAULT, 0).unwrap();
    assert_eq!(
        reader.poll(|| Ok::<_, ()>(())).unwrap().unwrap_err().code,
        "timeout"
    );
    assert_eq!(net.usage(), (0, 0));
    let (stream, _remote) = connect();
    let mut reader = HttpClientReader::new(stream, HttpRequestLimits::DEFAULT, 1000).unwrap();
    assert_eq!(reader.poll(|| Err("cancel")).unwrap_err(), "cancel");
    assert_eq!(net.usage(), (0, 0));
}

#[test]
fn fragmented_large_body_charges_new_bytes_without_reparsing_head() {
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    assert!(!buffer
        .feed(b"HTTP/1.1 200 OK\r\nContent-Length: 65536\r\n\r\n", false)
        .unwrap());
    for i in 0..65536 {
        assert_eq!(buffer.feed(b"x", false).unwrap(), i == 65535);
    }
    assert_eq!(buffer.response().unwrap().unwrap().body().len(), 65536);
}

#[test]
fn informational_heads_preserve_final_binary_response_at_every_split() {
    let wire = b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 103 Early Hints\r\nLink: </x>\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n\x00\xff";
    for split in 0..wire.len() {
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        assert!(!buffer.feed(&wire[..split], false).unwrap());
        assert!(buffer.feed(&wire[split..], false).unwrap());
        let response = buffer.response().unwrap().unwrap();
        assert_eq!(response.head().status, 200);
        assert_eq!(response.head().headers.len(), 1);
        assert_eq!(response.body(), b"\x00\xff");
    }
}
#[test]
fn informational_limits_framing_and_truncation_are_explicit() {
    let info = "HTTP/1.1 100 Continue\r\n\r\n";
    let final_head = "HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
    let wire = info.repeat(8) + final_head;
    let limits = HttpRequestLimits {
        head_bytes: wire.len(),
        ..HttpRequestLimits::DEFAULT
    };
    let mut buffer = HttpClientBuffer::new(limits).unwrap();
    assert!(buffer.feed(wire.as_bytes(), false).unwrap());
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits {
        head_bytes: wire.len() - 1,
        ..limits
    })
    .unwrap();
    assert_eq!(
        buffer.feed(wire.as_bytes(), false).unwrap_err().code,
        "limit"
    );
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    assert_eq!(
        buffer
            .feed((info.repeat(9) + final_head).as_bytes(), false)
            .unwrap_err()
            .code,
        "limit"
    );
    for wire in [
        "HTTP/1.1 100 Continue\r\nContent-Length: 0\r\n\r\n",
        "HTTP/1.1 103 Early Hints\r\nTransfer-Encoding: chunked\r\n\r\n",
        "HTTP/1.1 101 Switching Protocols\r\n\r\n",
    ] {
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        assert!(buffer.feed(wire.as_bytes(), false).is_err());
    }
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    assert_eq!(
        buffer.feed(info.as_bytes(), true).unwrap_err().code,
        "truncated"
    );
}

#[test]
fn informational_bytewise_input_and_original_error_offsets() {
    let prefix = b"HTTP/1.1 103 Early Hints\r\nLink: </asset>\r\n\r\n";
    let final_head = b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\n\r\n";
    let wire = [prefix.as_slice(), final_head.as_slice(), b"x"].concat();
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    for (index, byte) in wire.iter().enumerate() {
        assert_eq!(
            buffer.feed(&[*byte], false).unwrap(),
            index + 1 == wire.len()
        );
        if index + 1 < wire.len() {
            assert!(buffer.response().unwrap().is_none());
        }
    }
    assert_eq!(buffer.response().unwrap().unwrap().body(), b"x");

    let malformed = b"HTTP/1.1 200 OK\r\nBad Name: value\r\n\r\n";
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    assert!(!buffer.feed(prefix, false).unwrap());
    let error = buffer.feed(malformed, false).unwrap_err();
    assert_eq!(error.code, "syntax");
    assert_eq!(error.offset, prefix.len() + b"HTTP/1.1 200 OK\r\n".len());
    assert_eq!(buffer.feed(final_head, true).unwrap_err(), error);
    assert_eq!(buffer.response().unwrap_err(), error);

    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    let trailing = [wire.as_slice(), b"!"].concat();
    let error = buffer.feed(&trailing, false).unwrap_err();
    assert_eq!(error.code, "framing");
    assert_eq!(error.offset, wire.len());
}

#[test]
fn informational_heads_share_work_instead_of_resetting_it() {
    let head = b"HTTP/1.1 100 Continue\r\n\r\n";
    // Each fragment costs its bytes + one feed, plus three head-length units.
    let cost = head.len() * 4 + 1;
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits {
        work: cost,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert!(!buffer.feed(head, false).unwrap());
    let error = buffer.feed(head, false).unwrap_err();
    assert_eq!(error.code, "limit");
    assert_eq!(buffer.feed(b"", true).unwrap_err(), error);
    assert!(buffer.response().is_err());
}

#[test]
fn bodyless_get_responses_complete_at_every_split_without_body_budget() {
    let limits = HttpRequestLimits {
        body_bytes: 0,
        ..HttpRequestLimits::DEFAULT
    };
    for head in [
        "HTTP/1.1 204 No Content\r\n\r\n",
        "HTTP/1.1 304 Not Modified\r\n\r\n",
        "HTTP/1.1 304 Not Modified\r\nContent-Length: 999999\r\n\r\n",
    ] {
        let response = parse_http_client_response(head.as_bytes(), false, limits)
            .unwrap()
            .unwrap();
        assert!(response.body().is_empty());
        assert_eq!(response.head().body_length, 0);
        if head.contains("Content-Length") {
            assert_eq!(
                response.head().headers[0],
                ("Content-Length", b"999999".as_slice())
            );
        }
        for prefix in ["", "HTTP/1.1 103 Early Hints\r\n\r\n"] {
            let wire = format!("{prefix}{head}");
            for split in 0..wire.len() {
                let mut buffer = HttpClientBuffer::new(limits).unwrap();
                assert!(!buffer.feed(&wire.as_bytes()[..split], false).unwrap());
                assert!(buffer.feed(&wire.as_bytes()[split..], false).unwrap());
                let parsed = buffer.response().unwrap().unwrap();
                assert_eq!(parsed.head().status, response.head().status);
                assert_eq!(parsed.head().headers, response.head().headers);
                assert!(parsed.body().is_empty());
            }
            let mut buffer = HttpClientBuffer::new(limits).unwrap();
            let trailing = format!("{wire}x");
            let error = buffer.feed(trailing.as_bytes(), false).unwrap_err();
            assert_eq!((error.code, error.offset), ("framing", wire.len()));
            assert_eq!(buffer.feed(&[], true).unwrap_err(), error);
        }
    }
}

#[test]
fn bodyless_responses_refuse_invalid_or_ambiguous_framing() {
    for (status, fields, code) in [
        (204, "Content-Length: 0", "framing"),
        (204, "Content-Length: 1", "framing"),
        (204, "Transfer-Encoding: chunked", "unsupported"),
        (304, "Transfer-Encoding: chunked", "unsupported"),
        (304, "Content-Length: 0\r\nContent-Length: 0", "framing"),
        (304, "Content-Length: -1", "framing"),
        (304, "Content-Length:", "framing"),
        (
            304,
            "Content-Length: 99999999999999999999999999999999999999",
            "framing",
        ),
    ] {
        let wire = format!("HTTP/1.1 {status} Result\r\n{fields}\r\n\r\n");
        assert_eq!(
            parse_http_client_head(wire.as_bytes(), false, HttpRequestLimits::DEFAULT)
                .unwrap_err()
                .code,
            code
        );
    }
}

#[test]
fn reset_content_requires_explicit_zero_length() {
    for length in ["1", "999999"] {
        let wire = format!("HTTP/1.1 205 Reset Content\r\nContent-Length: {length}\r\n\r\n");
        assert_eq!(
            parse_http_client_head(wire.as_bytes(), false, HttpRequestLimits::DEFAULT)
                .unwrap_err()
                .code,
            "framing"
        );
    }
    let empty = b"HTTP/1.1 205 Reset Content\r\nContent-Length: 0\r\n\r\n";
    assert!(
        parse_http_client_response(empty, false, HttpRequestLimits::DEFAULT)
            .unwrap()
            .unwrap()
            .body()
            .is_empty()
    );
    // Unlike 204/304, 205 has no special framing rule: this profile still
    // requires Content-Length and refuses transfer encoding/EOF delimiting.
    assert_eq!(
        parse_http_client_head(
            b"HTTP/1.1 205 Reset Content\r\n\r\n",
            false,
            HttpRequestLimits::DEFAULT
        )
        .unwrap_err()
        .code,
        "framing"
    );
}

#[test]
fn head_responses_use_method_custody_instead_of_metadata_length() {
    let limits = HttpRequestLimits {
        body_bytes: 0,
        ..HttpRequestLimits::DEFAULT
    };
    for fields in ["", "Content-Length: 999999\r\n"] {
        let head = format!("HTTP/1.1 200 OK\r\n{fields}\r\n");
        for prefix in ["", "HTTP/1.1 103 Early Hints\r\n\r\n"] {
            let wire = format!("{prefix}{head}");
            for split in 0..wire.len() {
                let mut buffer = HttpClientBuffer::for_head(limits).unwrap();
                assert!(!buffer.feed(&wire.as_bytes()[..split], false).unwrap());
                assert!(buffer.feed(&wire.as_bytes()[split..], false).unwrap());
                let response = buffer.response().unwrap().unwrap();
                assert_eq!(response.head().status, 200);
                assert!(response.body().is_empty());
            }
            let mut buffer = HttpClientBuffer::for_head(limits).unwrap();
            let error = buffer
                .feed(format!("{wire}x").as_bytes(), false)
                .unwrap_err();
            assert_eq!((error.code, error.offset), ("framing", wire.len()));
        }
        // The same wire remains invalid for GET with zero body allowance.
        assert!(parse_http_client_response(head.as_bytes(), false, limits).is_err());
    }
    for fields in [
        "Content-Length: -1",
        "Content-Length: 99999999999999999999999999999",
        "Content-Length: 0\r\nContent-Length: 0",
        "Transfer-Encoding: chunked",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\n{fields}\r\n\r\n");
        let mut buffer = HttpClientBuffer::for_head(limits).unwrap();
        assert!(buffer.feed(wire.as_bytes(), false).is_err());
        assert!(buffer.response().is_err());
    }
}

#[test]
fn chunked_client_preserves_binary_at_every_split_and_needs_no_eof() {
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: ChUnKeD\r\nX-Test: yes\r\n\r\n";
    let chunks = b"1;name=\"value\"\r\n\x00\r\n1\r\n\xff\r\n0\r\n\r\n";
    for prefix in [b"".as_slice(), b"HTTP/1.1 103 Early Hints\r\n\r\n"] {
        let wire = [prefix, head, chunks].concat();
        for split in 0..wire.len() {
            let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
            assert!(!buffer.feed(&wire[..split], false).unwrap());
            assert!(buffer.response().unwrap().is_none());
            assert!(buffer.feed(&wire[split..], false).unwrap());
            let response = buffer.response().unwrap().unwrap();
            assert_eq!(response.head().status, 200);
            assert_eq!(response.head().body_length, 2);
            assert_eq!(response.head().headers.len(), 2);
            assert_eq!(response.body(), &[0, 255]);
            let mut truncated = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
            assert_eq!(
                truncated.feed(&wire[..split], true).unwrap_err().code,
                "truncated"
            );
        }
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        let error = buffer
            .feed(&[wire.as_slice(), b"x"].concat(), false)
            .unwrap_err();
        assert_eq!((error.code, error.offset), ("framing", wire.len()));
        assert_eq!(buffer.feed(&[], true).unwrap_err(), error);
        assert!(buffer.response().is_err());
    }
    // Borrowed pure frame parsers cannot own a decoded body and retain refusal.
    assert_eq!(
        parse_http_client_head(head, false, HttpRequestLimits::DEFAULT)
            .unwrap_err()
            .code,
        "unsupported"
    );
}

#[test]
fn chunked_client_refuses_ambiguous_and_unsupported_heads() {
    for fields in [
        "Transfer-Encoding: chunked\r\nContent-Length: 0",
        "Content-Length: 0\r\nTransfer-Encoding: chunked",
        "Transfer-Encoding: chunked\r\nTransfer-Encoding: chunked",
        "Transfer-Encoding: gzip, chunked",
        "Transfer-Encoding: chunked, gzip",
        "Transfer-Encoding: identity",
    ] {
        let wire = format!("HTTP/1.1 200 OK\r\n{fields}\r\n\r\n0\r\n\r\n");
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        assert!(buffer.feed(wire.as_bytes(), false).is_err());
        assert!(buffer.response().is_err());
    }
    for status in [100, 101, 204, 205, 304] {
        let wire =
            format!("HTTP/1.1 {status} Result\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n");
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        assert!(buffer.feed(wire.as_bytes(), false).is_err());
    }
    let mut head = HttpClientBuffer::for_head(HttpRequestLimits::DEFAULT).unwrap();
    assert!(head
        .feed(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n",
            false
        )
        .is_err());
}

#[test]
fn chunked_client_limits_work_and_errors_remain_cumulative() {
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";
    let body = b"2\r\nab\r\n0\r\n\r\n";
    let exact_work = head.len() * 4 + body.len() * 2 + 1 + 8;
    let limits = HttpRequestLimits {
        body_bytes: 2,
        work: exact_work,
        ..HttpRequestLimits::DEFAULT
    };
    let wire = [head.as_slice(), body].concat();
    let mut exact = HttpClientBuffer::new(limits).unwrap();
    assert!(exact.feed(&wire, false).unwrap());
    for limits in [
        HttpRequestLimits {
            body_bytes: 1,
            ..limits
        },
        HttpRequestLimits {
            work: exact_work - 1,
            ..limits
        },
    ] {
        let mut buffer = HttpClientBuffer::new(limits).unwrap();
        assert_eq!(buffer.feed(&wire, false).unwrap_err().code, "limit");
    }
    let mut prefixed = HttpClientBuffer::new(limits).unwrap();
    assert_eq!(
        prefixed
            .feed(
                &[b"HTTP/1.1 103 Early Hints\r\n\r\n".as_slice(), &wire].concat(),
                false
            )
            .unwrap_err()
            .code,
        "limit"
    );
    let mut empty = HttpClientBuffer::new(HttpRequestLimits {
        body_bytes: 0,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert!(empty
        .feed(&[head.as_slice(), b"0\r\n\r\n"].concat(), false)
        .unwrap());
    assert!(empty.response().unwrap().unwrap().body().is_empty());
    for body in [
        b"z\r\n".as_slice(),
        b"0\r\nX-Trailer: value\r\n\r\n",
        b"1\r\naX",
    ] {
        let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
        assert!(!buffer.feed(head, false).unwrap());
        let error = buffer.feed(body, false).unwrap_err();
        assert!(error.offset >= head.len());
        assert_eq!(buffer.feed(b"0\r\n\r\n", false).unwrap_err(), error);
        assert!(buffer.response().is_err());
    }
}

#[test]
fn chunked_client_bytewise_progress_and_encoded_ceiling_are_bounded() {
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";
    let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    for byte in head.iter().chain(b"10000\r\n") {
        assert!(!buffer.feed(&[*byte], false).unwrap());
    }
    for _ in 0..65536 {
        assert!(!buffer.feed(&[255], false).unwrap());
    }
    assert!(buffer.response().unwrap().is_none());
    assert!(buffer.feed(b"\r\n0\r\n\r\n", false).unwrap());
    assert_eq!(buffer.response().unwrap().unwrap().body(), vec![255; 65536]);

    // With zero decoded allowance, head_bytes is also the encoded-body cap.
    let limits = HttpRequestLimits {
        head_bytes: head.len(),
        body_bytes: 0,
        ..HttpRequestLimits::DEFAULT
    };
    let chunk = format!("0;x={}\r\n\r\n", "a".repeat(head.len() - 8));
    assert_eq!(chunk.len(), head.len());
    let mut exact = HttpClientBuffer::new(limits).unwrap();
    assert!(!exact.feed(head, false).unwrap());
    assert!(exact.feed(chunk.as_bytes(), false).unwrap());
    let mut over = HttpClientBuffer::new(limits).unwrap();
    assert!(!over.feed(head, false).unwrap());
    let oversized = format!("0;x={}\r\n\r\n", "a".repeat(head.len() - 7));
    let error = over.feed(oversized.as_bytes(), false).unwrap_err();
    assert_eq!((error.code, error.offset), ("limit", head.len() * 2));
    assert!(over.response().is_err());
}

#[test]
fn close_delimited_binary_and_empty_bodies_publish_only_at_eof() {
    let head = b"HTTP/1.1 200 OK\r\nX-Test: raw\r\n\r\n";
    for prefix in [b"".as_slice(), b"HTTP/1.1 103 Early Hints\r\n\r\n"] {
        for body in [b"".as_slice(), b"\x00\xffHTTP/1.1 200 Body text\r\n\r\n"] {
            let wire = [prefix, head, body].concat();
            for split in 0..=wire.len() {
                let mut buffer = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
                assert!(!buffer.feed(&wire[..split], false).unwrap());
                assert!(buffer.response().unwrap().is_none());
                assert!(!buffer.feed(&wire[split..], false).unwrap());
                assert!(buffer.response().unwrap().is_none());
                assert!(buffer.feed(&[], true).unwrap());
                let response = buffer.response().unwrap().unwrap();
                assert_eq!(response.head().status, 200);
                assert_eq!(response.head().headers, [("X-Test", b"raw".as_slice())]);
                assert_eq!(response.head().body_length, body.len());
                assert_eq!(response.body(), body);
            }
            let mut immediate = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
            assert!(immediate.feed(&wire, true).unwrap());
            assert_eq!(immediate.response().unwrap().unwrap().body(), body);
        }
    }
    assert_eq!(
        parse_http_client_head(head, true, HttpRequestLimits::DEFAULT)
            .unwrap_err()
            .code,
        "framing"
    );
    let mut head_request = HttpClientBuffer::for_head(HttpRequestLimits::DEFAULT).unwrap();
    assert!(head_request.feed(head, false).unwrap());
}

#[test]
fn close_delimited_limits_and_partial_heads_never_publish() {
    let head = b"HTTP/1.1 200 OK\r\n\r\n";
    let limits = HttpRequestLimits {
        body_bytes: 2,
        ..HttpRequestLimits::DEFAULT
    };
    for split in 0..=head.len() + 3 {
        let wire = [head.as_slice(), b"abc"].concat();
        let mut buffer = HttpClientBuffer::new(limits).unwrap();
        let first = buffer.feed(&wire[..split], false);
        let error = match first {
            Err(error) => error,
            Ok(false) => buffer.feed(&wire[split..], true).unwrap_err(),
            Ok(true) => panic!("published before EOF"),
        };
        assert_eq!((error.code, error.offset), ("limit", head.len() + 2));
        assert_eq!(buffer.feed(&[], true).unwrap_err(), error);
        assert!(buffer.response().is_err());
    }
    let mut exact = HttpClientBuffer::new(limits).unwrap();
    assert!(!exact.feed(head, false).unwrap());
    assert!(!exact.feed(b"ab", false).unwrap());
    assert!(exact.feed(&[], true).unwrap());
    assert_eq!(exact.response().unwrap().unwrap().body(), b"ab");
    let mut empty = HttpClientBuffer::new(HttpRequestLimits {
        body_bytes: 0,
        ..limits
    })
    .unwrap();
    assert!(!empty.feed(head, false).unwrap());
    assert!(empty.feed(&[], true).unwrap());
    for length in 0..head.len() {
        let mut buffer = HttpClientBuffer::new(limits).unwrap();
        assert_eq!(
            buffer.feed(&head[..length], true).unwrap_err().code,
            "truncated"
        );
    }
    // The initial head consumes its allowance; EOF is not a fresh work budget.
    let mut budget = HttpClientBuffer::new(HttpRequestLimits {
        work: head.len() * 4 + 1,
        ..limits
    })
    .unwrap();
    assert!(!budget.feed(head, false).unwrap());
    assert_eq!(budget.feed(&[], true).unwrap_err().code, "limit");
    assert!(budget.response().is_err());
}

#[test]
#[cfg(target_os = "linux")]
fn close_delimited_pending_reader_releases_on_deadline_and_cancellation() {
    use std::{io::Write, net::TcpListener, time::Duration};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut net = LoopbackNetwork::default();
    let port = listener.local_addr().unwrap().port();
    net.grant_connect_port(port).unwrap();
    for cancel in [false, true] {
        let stream = net.connect(port, || Ok::<_, ()>(())).unwrap().unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        peer.write_all(b"HTTP/1.1 200 OK\r\n\r\npartial").unwrap();
        let mut reader = HttpClientReader::new(stream, HttpRequestLimits::DEFAULT, 1000).unwrap();
        assert!(!reader.poll(|| Ok::<_, ()>(())).unwrap().unwrap());
        assert!(reader.response().unwrap().is_none());
        if cancel {
            assert_eq!(reader.poll(|| Err("cancel")).unwrap_err(), "cancel");
        } else {
            std::thread::sleep(Duration::from_millis(1010));
            assert_eq!(
                reader.poll(|| Ok::<_, ()>(())).unwrap().unwrap_err().code,
                "timeout"
            );
        }
        assert_eq!(net.usage(), (0, 0));
        assert!(reader.response().unwrap().is_none());
    }
}

#[test]
fn explicitly_discarded_client_trailers_never_merge_or_publish_early() {
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTrailer: X-End\r\nX-End: original\r\n\r\n";
    let wire = [head.as_slice(), b"2\r\n\x00\xff\r\n0\r\nX-End: replacement\r\nX-End: repeated\r\nContent-Digest: unverified\r\n\r\n"].concat();
    for split in 0..wire.len() {
        let mut buffer =
            HttpClientBuffer::with_discarded_trailers(HttpRequestLimits::DEFAULT).unwrap();
        assert!(!buffer.feed(&wire[..split], false).unwrap());
        assert!(buffer.response().unwrap().is_none());
        assert!(buffer.feed(&wire[split..], false).unwrap());
        let response = buffer.response().unwrap().unwrap();
        assert_eq!(response.body(), &[0, 255]);
        assert_eq!(response.head().headers.len(), 3);
        assert_eq!(
            response.head().headers[2],
            ("X-End", b"original".as_slice())
        );
        let mut truncated =
            HttpClientBuffer::with_discarded_trailers(HttpRequestLimits::DEFAULT).unwrap();
        assert_eq!(
            truncated.feed(&wire[..split], true).unwrap_err().code,
            "truncated"
        );
    }
    let mut default = HttpClientBuffer::new(HttpRequestLimits::DEFAULT).unwrap();
    assert!(default.feed(&wire, false).is_err());
}

#[test]
fn client_trailer_discard_refuses_prohibited_fields_declarations_and_limits() {
    for declaration in ["", "X,", "Bad Name", "Set-Cookie", "X\r\nTrailer: Y"] {
        let wire = format!("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTrailer: {declaration}\r\n\r\n0\r\n\r\n");
        let mut buffer =
            HttpClientBuffer::with_discarded_trailers(HttpRequestLimits::DEFAULT).unwrap();
        assert!(buffer.feed(wire.as_bytes(), false).is_err());
        assert!(buffer.response().is_err());
    }
    let mut fixed = HttpClientBuffer::with_discarded_trailers(HttpRequestLimits::DEFAULT).unwrap();
    assert!(fixed
        .feed(
            b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nTrailer: X\r\n\r\n",
            false
        )
        .is_err());
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";
    for field in [
        "Set-Cookie: secret",
        "Content-Length: 0",
        "Authorization: secret",
        " Bad: folded",
        "X: bad\x7f",
    ] {
        let wire = [head.as_slice(), format!("0\r\n{field}\r\n\r\n").as_bytes()].concat();
        let mut buffer =
            HttpClientBuffer::with_discarded_trailers(HttpRequestLimits::DEFAULT).unwrap();
        let error = buffer.feed(&wire, false).unwrap_err();
        assert!(error.offset >= head.len());
        assert_eq!(buffer.feed(&[], true).unwrap_err(), error);
        assert!(buffer.response().is_err());
    }
    let wire = [head.as_slice(), b"0\r\nX: a\r\nY: b\r\n\r\n"].concat();
    let mut limited = HttpClientBuffer::with_discarded_trailers(HttpRequestLimits {
        headers: 1,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert_eq!(limited.feed(&wire, false).unwrap_err().code, "limit");
    let mut work = HttpClientBuffer::with_discarded_trailers(HttpRequestLimits {
        work: 250,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert_eq!(work.feed(&wire, false).unwrap_err().code, "limit");
}

#[test]
fn client_trailer_discard_inherits_byte_line_and_declaration_count_limits() {
    let head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";
    let limits = HttpRequestLimits {
        head_bytes: head.len(),
        body_bytes: 100,
        ..HttpRequestLimits::DEFAULT
    };
    for extra in [0, 1] {
        let trailer = format!("X: {}\r\n\r\n", "a".repeat(head.len() - 7 + extra));
        let wire = [head.as_slice(), b"0\r\n", trailer.as_bytes()].concat();
        let mut buffer = HttpClientBuffer::with_discarded_trailers(limits).unwrap();
        if extra == 0 {
            assert!(buffer.feed(&wire, false).unwrap());
            assert!(buffer.response().unwrap().unwrap().body().is_empty());
        } else {
            assert_eq!(buffer.feed(&wire, false).unwrap_err().code, "limit");
        }
    }
    let limits = HttpRequestLimits {
        line_bytes: b"Transfer-Encoding: chunked".len(),
        ..HttpRequestLimits::DEFAULT
    };
    let trailer = format!("0\r\nX: {}\r\n\r\n", "a".repeat(limits.line_bytes));
    let mut buffer = HttpClientBuffer::with_discarded_trailers(limits).unwrap();
    assert!(!buffer.feed(head, false).unwrap());
    assert_eq!(
        buffer.feed(trailer.as_bytes(), false).unwrap_err().code,
        "limit"
    );
    let mut buffer = HttpClientBuffer::with_discarded_trailers(HttpRequestLimits {
        headers: 2,
        ..HttpRequestLimits::DEFAULT
    })
    .unwrap();
    assert_eq!(
        buffer
            .feed(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTrailer: A,B,C\r\n\r\n0\r\n\r\n",
                false
            )
            .unwrap_err()
            .code,
        "limit"
    );
}
