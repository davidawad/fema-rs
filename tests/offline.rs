use fema::Client;

#[test]
#[expect(
    clippy::panic_in_result_fn,
    reason = "fixture assertions compare the preserved upstream JSON shape"
)]
fn parses_synthesized_openfema_collection_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let value: serde_json::Value = serde_json::from_str(include_str!("fixtures/collection.json"))?;
    assert_eq!(value["NfipClaims"][0]["reportedZipCode"], "10001");
    assert_eq!(value["metadata"]["count"], 1);
    let _client = Client::new().offline(true);
    Ok(())
}

#[test]
fn bounded_request_returns_when_upstream_stalls() {
    use std::io::Read;
    use std::time::{Duration, Instant};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/data", listener.local_addr().expect("addr"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);
        std::thread::sleep(Duration::from_millis(200));
    });

    let started = Instant::now();
    let error = Client::new()
        .get_json_with_timeout(&url, Duration::from_millis(25))
        .expect_err("stalled upstream should time out");
    assert!(started.elapsed() < Duration::from_millis(500));
    assert!(matches!(error, fema::Error::Http(_)));
    server.join().expect("server exits");
}

#[test]
fn http_error_preserves_short_upstream_messages() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/data", listener.local_addr().expect("addr"));
    let body = r#"{"code":"OF_OQP_002","message":"Field countyCode not found"}"#;
    let expected_body = body.to_owned();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);
        write!(
            stream,
            "HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .expect("respond");
    });

    let error = Client::new()
        .get_json(&url)
        .expect_err("upstream error should be returned");
    assert_eq!(
        error.to_string(),
        format!("FEMA returned HTTP 400 for {url}: {expected_body}")
    );
    server.join().expect("server exits");
}

#[test]
fn fema_403_says_the_network_may_be_blocked() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/data", listener.local_addr().expect("addr"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);
        write!(
            stream,
            "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .expect("respond");
    });

    let error = Client::new()
        .get_json(&url)
        .expect_err("FEMA 403 should be returned as a blocked source");
    assert_eq!(
        error.to_string(),
        format!("FEMA refused the request, as it does for some networks (HTTP 403 for {url})")
    );
    server.join().expect("server exits");
}

#[test]
fn requests_identify_the_client_and_accept_json() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/data", listener.local_addr().expect("addr"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = Vec::new();
        let mut chunk = [0_u8; 1024];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            let read = stream.read(&mut chunk).expect("request");
            assert_ne!(read, 0, "client closed before sending request headers");
            request.extend_from_slice(&chunk[..read]);
        }
        let body = r#"{"ok":true}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .expect("respond");
        request
    });

    let response = fema::Client::new()
        .get_json(&url)
        .expect("local JSON response");
    assert_eq!(response["ok"], true);
    let request = String::from_utf8(server.join().expect("server exits")).expect("request UTF-8");
    assert!(
        request
            .lines()
            .any(|line| { line.eq_ignore_ascii_case("user-agent: fema-rs/0.1",) }),
        "request did not carry the descriptive User-Agent: {request}"
    );
    assert!(
        request
            .lines()
            .any(|line| line.eq_ignore_ascii_case("accept: application/json")),
        "request did not carry the JSON Accept header: {request}"
    );
}

#[test]
fn http_error_truncates_long_upstream_bodies() {
    use std::io::{Read, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/data", listener.local_addr().expect("addr"));
    let body = "x".repeat(301);
    let expected_body = body[..300].to_owned();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);
        write!(
            stream,
            "HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .expect("respond");
    });

    let error = Client::new()
        .get_json(&url)
        .expect_err("upstream error should be returned");
    assert_eq!(
        error.to_string(),
        format!("FEMA returned HTTP 400 for {url}: {expected_body}")
    );
    server.join().expect("server exits");
}

#[test]
#[ignore = "queries the live FEMA OpenFEMA host"]
fn live_openfema_claim_query() {
    let url="https://www.fema.gov/api/open/v3/NfipClaims?$filter=reportedZipCode%20eq%20%2710001%27&$top=1";
    let response = Client::new()
        .get_json(url)
        .expect("OpenFEMA should return a JSON collection");
    assert!(response["NfipClaims"].is_array());
}

#[test]
#[cfg(feature = "cache")]
fn live_answer_is_stored_and_served_only_when_the_source_goes_away() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/data", listener.local_addr().expect("addr"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut request = [0_u8; 1024];
        let _ = stream.read(&mut request);
        let body = r#"{"rows":[1]}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .expect("respond");
    });
    let dir = std::env::temp_dir().join(format!("fema-ephemeral-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let client = Client::new().with_cache_dir(&dir);
    client.get_json(&url).expect("live answer");
    assert_eq!(client.trail().take(), Some(ephemeral_cache::Source::Api));
    server.join().expect("server exits and stops listening");
    let cached = client
        .get_json(&url)
        .expect("cache answers when live fails");
    assert_eq!(cached["rows"][0], 1);
    assert_eq!(client.trail().take(), Some(ephemeral_cache::Source::Cache));
    let _ = std::fs::remove_dir_all(dir);
}
