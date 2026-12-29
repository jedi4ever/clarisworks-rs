use super::request::*;

fn parse(text: &str) -> Result<Request, RequestError> {
    read_request(&mut text.as_bytes())
}

#[test]
fn splits_path_and_query() {
    let request = parse("GET /file?p=a%2Fb&tab=info HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    assert_eq!(request.method, Method::Get);
    assert_eq!(request.path, "/file");
    assert_eq!(request.query, "p=a%2Fb&tab=info");
}

#[test]
fn accepts_head_and_bare_newlines() {
    let request = parse("HEAD / HTTP/1.0\n\n").unwrap();
    assert_eq!(request.method, Method::Head);
    assert_eq!(request.query, "");
}

#[test]
fn refuses_other_methods() {
    for method in ["POST", "PUT", "DELETE", "OPTIONS", "TRACE", "PATCH"] {
        let head = format!("{method} / HTTP/1.1\r\n\r\n");
        assert_eq!(parse(&head), Err(RequestError::MethodNotAllowed), "{method}");
    }
}

#[test]
fn refuses_malformed_heads() {
    for head in [
        "GET\r\n\r\n",
        "GET / HTTP/2\r\n\r\n",
        "GET http://evil/ HTTP/1.1\r\n\r\n",
        "GET /a b HTTP/1.1\r\n\r\n",
        "get / HTTP/1.1\r\n\r\n",
        "GET /\u{e9} HTTP/1.1\r\n\r\n",
    ] {
        assert_eq!(parse(head), Err(RequestError::Malformed), "{head:?}");
    }
}

#[test]
fn refuses_heads_over_the_limit() {
    let long = format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(MAX_REQUEST_BYTES));
    assert_eq!(parse(&long), Err(RequestError::TooLarge));
    let endless = format!("GET / HTTP/1.1\r\nX: {}", "a".repeat(3 * MAX_REQUEST_BYTES));
    assert_eq!(parse(&endless), Err(RequestError::TooLarge));
}

#[test]
fn incomplete_heads_are_reported() {
    assert_eq!(parse("GET / HTTP/1.1\r\nHost"), Err(RequestError::Incomplete));
    assert_eq!(parse(""), Err(RequestError::Incomplete));
}

#[test]
fn truncating_a_head_at_every_length_never_panics() {
    let head = "GET /file?p=x HTTP/1.1\r\nHost: a\r\n\r\n";
    for end in 0..head.len() {
        let _ = parse(&head[..end]);
    }
}
