//! `appendix/goto_url_converter`, checked offline against a local mock server.

use data_for_seo::{AppendixApiGotoUrlConverterPost, DataForSeoClient};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

const ANSWER: &str = r#"{
    "version": "0.1.20261220",
    "status_code": 20000,
    "status_message": "Ok.",
    "time": "1.2 sec.",
    "cost": 0.002,
    "tasks_count": 1,
    "tasks_error": 0,
    "tasks": [{
        "id": "11111111-1111-1111-1111-111111111111",
        "status_code": 20000,
        "status_message": "Ok.",
        "time": "1.1 sec.",
        "cost": 0.002,
        "result_count": 2,
        "path": ["v3", "appendix", "goto_url_converter"],
        "data": {"api": "appendix", "function": "goto_url_converter"},
        "result": [
            {"goto": "https://google.com/goto?url=AAA", "url": "https://example.com/"},
            {"goto": "https://google.com/goto?url=BBB", "url": null}
        ]
    }]
}"#;

/// Answers one POST with [`ANSWER`]. Returns the base URL and the path and body it got.
fn serve() -> (String, mpsc::Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut first = String::new();
        reader.read_line(&mut first).unwrap();
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some(value) = line
                .split_once(':')
                .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .map(|(_, value)| value.trim())
            {
                length = value.parse().unwrap();
            }
        }
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body).unwrap();
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{ANSWER}",
            ANSWER.len()
        );
        stream.write_all(response.as_bytes()).unwrap();
        sender
            .send((
                first.split_whitespace().nth(1).unwrap().to_string(),
                String::from_utf8(body).unwrap(),
            ))
            .unwrap();
    });
    (base, receiver)
}

#[tokio::test]
async fn goto_url_converter_posts_urls_and_reads_destinations() {
    let (base, received) = serve();
    let mut request = AppendixApiGotoUrlConverterPost::new(vec![
        "https://google.com/goto?url=AAA".to_string(),
        "https://google.com/goto?url=BBB".to_string(),
    ]);
    request.tag = Some("t1".to_string());
    let response = DataForSeoClient::new("login", "password")
        .with_base_url(&base)
        .appendix()
        .goto_url_converter(vec![request])
        .await
        .unwrap();

    let (path, body) = received.recv().unwrap();
    assert_eq!(path, "/v3/appendix/goto_url_converter");
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        body,
        json!([{
            "goto_urls": ["https://google.com/goto?url=AAA", "https://google.com/goto?url=BBB"],
            "tag": "t1"
        }])
    );

    let results = response.into_results();
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0].goto.as_deref(),
        Some("https://google.com/goto?url=AAA")
    );
    assert_eq!(results[0].url.as_deref(), Some("https://example.com/"));
    assert_eq!(results[1].url, None);
}

#[test]
fn request_omits_tag_when_unset() {
    let request =
        AppendixApiGotoUrlConverterPost::new(vec!["https://google.com/goto?url=AAA".to_string()]);
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({"goto_urls": ["https://google.com/goto?url=AAA"]})
    );
}
