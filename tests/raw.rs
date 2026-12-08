//! `get_raw` / `post_raw` against a local mock server: the request that is sent and how the
//! answer is read, without calling DataForSEO.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use data_for_seo::DataForSeoClient;
use data_for_seo::error::DataForSeoError;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

/// What the mock server received.
#[derive(Debug)]
struct Received {
    method: String,
    path: String,
    authorization: String,
    content_type: Option<String>,
    body: String,
}

/// Answers one request with `status` and `body`. Returns the base URL and the request it got.
fn serve(status: u16, body: &str) -> (String, mpsc::Receiver<Received>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let answer = format!(
        "HTTP/1.1 {status} Mock\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut first = String::new();
        reader.read_line(&mut first).unwrap();
        let mut parts = first.split_whitespace();
        let method = parts.next().unwrap().to_string();
        let path = parts.next().unwrap().to_string();
        let (mut length, mut authorization, mut content_type) = (0, String::new(), None);
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                let value = value.trim().to_string();
                match name.to_ascii_lowercase().as_str() {
                    "content-length" => length = value.parse().unwrap(),
                    "authorization" => authorization = value,
                    "content-type" => content_type = Some(value),
                    _ => {}
                }
            }
        }
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body).unwrap();
        stream.write_all(answer.as_bytes()).unwrap();
        // A test that does not look at the request has dropped the receiver
        let _ = sender.send(Received {
            method,
            path,
            authorization,
            content_type,
            body: String::from_utf8(body).unwrap(),
        });
    });
    (base, receiver)
}

fn client(base: &str) -> DataForSeoClient {
    DataForSeoClient::new("login", "password").with_base_url(format!("{base}/"))
}

fn basic() -> String {
    format!("Basic {}", BASE64_STANDARD.encode("login:password"))
}

#[tokio::test]
async fn get_raw_sends_a_get_and_keeps_every_field() {
    let answer = r#"{"version": "0.1", "status_code": 20000, "tasks": [{"id": "t1", "result": [{"money": {"balance": 1.5}, "a_new_field": [1, 2]}]}]}"#;
    let (base, received) = serve(200, answer);

    let value = client(&base)
        .get_raw("/v3/appendix/user_data")
        .await
        .unwrap();

    assert_eq!(value, serde_json::from_str::<Value>(answer).unwrap());
    let received = received.recv().unwrap();
    assert_eq!(received.method, "GET");
    assert_eq!(received.path, "/v3/appendix/user_data");
    assert_eq!(received.authorization, basic());
    assert_eq!(received.body, "");
    assert_eq!(received.content_type, None);
}

#[tokio::test]
async fn post_raw_sends_the_body_as_json() {
    let answer =
        r#"{"status_code": 20000, "cost": 0.0012, "tasks": [{"id": "t1", "data": {"tag": "k1"}}]}"#;
    let (base, received) = serve(200, answer);
    let body = json!([{"keyword": "rust", "location_code": 2392, "tag": "k1"}]);

    let value = client(&base)
        .post_raw("/v3/serp/google/organic/task_post", &body)
        .await
        .unwrap();

    assert_eq!(value["tasks"][0]["data"]["tag"], "k1");
    let received = received.recv().unwrap();
    assert_eq!(received.method, "POST");
    assert_eq!(received.path, "/v3/serp/google/organic/task_post");
    assert_eq!(received.authorization, basic());
    assert_eq!(received.content_type.as_deref(), Some("application/json"));
    assert_eq!(serde_json::from_str::<Value>(&received.body).unwrap(), body);
}

#[tokio::test]
async fn an_error_in_a_200_answer_is_returned_as_json() {
    // DataForSEO reports many errors in the envelope of a 200 answer
    let answer = r#"{"status_code": 40501, "status_message": "Invalid Field", "tasks": []}"#;
    let (base, _) = serve(200, answer);

    let value = client(&base).get_raw("/v3/x").await.unwrap();

    assert_eq!(value["status_code"], 40501);
}

#[tokio::test]
async fn an_http_error_status_is_an_api_error() {
    let answer = r#"{"status_code": 40100, "status_message": "You are not authorized"}"#;
    let (base, _) = serve(401, answer);

    let error = client(&base)
        .post_raw("/v3/x", &json!([]))
        .await
        .unwrap_err();

    let DataForSeoError::Api(api) = &error else {
        panic!("{error:?}");
    };
    assert_eq!((api.http_status, api.status_code), (401, 40100));
    assert_eq!(api.status_message, "You are not authorized");
}

#[tokio::test]
async fn a_body_that_is_not_json_is_an_http_error() {
    let (base, _) = serve(502, "Bad Gateway");

    let error = client(&base).get_raw("/v3/x").await.unwrap_err();

    let DataForSeoError::Http(http) = &error else {
        panic!("{error:?}");
    };
    assert_eq!(
        (http.http_status, http.response_body.as_str()),
        (502, "Bad Gateway")
    );
}

#[tokio::test]
async fn a_refused_connection_is_a_system_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);

    let error = client(&base).get_raw("/v3/x").await.unwrap_err();

    assert!(matches!(error, DataForSeoError::System(_)), "{error:?}");
    assert_eq!(error.http_status(), 0);
}

#[tokio::test]
async fn a_path_without_a_leading_slash_is_not_sent() {
    // "@host/x" joined to the base URL would send the credentials to "host"
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let client = client(&base);

    for path in ["@example.com/v3/x", "v3/x", ""] {
        let error = client.get_raw(path).await.unwrap_err();
        assert!(matches!(error, DataForSeoError::System(_)), "{error:?}");
        let error = client.post_raw(path, &json!([])).await.unwrap_err();
        assert!(matches!(error, DataForSeoError::System(_)), "{error:?}");
    }
    assert!(listener.accept().is_err(), "a request was sent");
}

#[tokio::test]
#[ignore = "requires DataForSEO credentials"]
async fn raw_requests_against_the_live_api() {
    dotenvy::dotenv().ok();
    let id = std::env::var("ID").unwrap();
    let pass = std::env::var("PASSWORD").unwrap();
    let client = DataForSeoClient::new(id, pass);

    // Free: the account's balance and limits
    let user = client.get_raw("/v3/appendix/user_data").await.unwrap();
    assert_eq!(user["status_code"], 20000, "{user}");
    assert!(user["tasks"][0]["result"][0]["money"]["balance"].is_number());

    // One live search, first 10 results
    let serp = client
        .post_raw(
            "/v3/serp/google/organic/live/advanced",
            &json!([{"keyword": "rust", "location_code": 2392, "language_code": "ja", "depth": 10, "tag": "raw-live"}]),
        )
        .await
        .unwrap();
    let task = &serp["tasks"][0];
    assert_eq!(task["status_code"], 20000, "{task}");
    assert_eq!(task["data"]["tag"], "raw-live");
    assert!(task["result"][0]["items"].is_array());

    // An error DataForSEO reports inside a 200 answer stays in the JSON. An unknown field
    // name is ignored (and billed), so an unknown location is used
    let bad = client
        .post_raw(
            "/v3/serp/google/organic/live/advanced",
            &json!([{"keyword": "rust", "location_code": 999999999, "language_code": "ja"}]),
        )
        .await
        .unwrap();
    assert_eq!(bad["status_code"], 20000, "{bad}");
    assert_eq!(bad["tasks"][0]["status_code"], 40501, "{bad}");

    // An unknown path is an HTTP error
    let error = client.get_raw("/v3/no_such_endpoint").await.unwrap_err();
    assert_eq!(
        (error.http_status(), error.api_status_code()),
        (404, Some(40400))
    );
}
