//! Google Web Mode SERP endpoints, checked offline against a local mock server.

use data_for_seo::entity::SerpApiGoogleOrganicItem;
use data_for_seo::{DataForSeoClient, SerpApiGoogleWebModeTaskPostRequest};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;

const ID: &str = "11111111-1111-1111-1111-111111111111";

const EMPTY: &str = r#"{"version":"0.1.20261220","status_code":20000,"status_message":"Ok.","time":"0 sec.","cost":0,"tasks_count":0,"tasks_error":0,"tasks":[]}"#;

const ADVANCED: &str = r#"{
    "version": "0.1.20261220",
    "status_code": 20000,
    "status_message": "Ok.",
    "time": "3.2 sec.",
    "cost": 0.002,
    "tasks_count": 1,
    "tasks_error": 0,
    "tasks": [{
        "id": "11111111-1111-1111-1111-111111111111",
        "status_code": 20000,
        "status_message": "Ok.",
        "time": "3.1 sec.",
        "cost": 0.002,
        "result_count": 1,
        "path": ["v3", "serp", "google", "web_mode", "live", "advanced"],
        "data": {"api": "serp", "function": "live", "se": "google", "se_type": "web_mode"},
        "result": [{
            "keyword": "albert einstein",
            "type": "web_mode",
            "se_domain": "google.com",
            "location_code": 2840,
            "language_code": "en",
            "check_url": "https://www.google.com/search?q=albert+einstein&udm=14",
            "datetime": "2026-12-20 10:00:00 +00:00",
            "spell": null,
            "refinement_chips": null,
            "item_types": ["organic"],
            "se_results_count": 0,
            "pages_count": 1,
            "items_count": 1,
            "items": [{
                "type": "organic",
                "rank_group": 1,
                "rank_absolute": 1,
                "page": 1,
                "domain": "en.wikipedia.org",
                "title": "Albert Einstein - Wikipedia",
                "url": "https://en.wikipedia.org/wiki/Albert_Einstein"
            }]
        }]
    }]
}"#;

/// What the mock server received.
struct Received {
    method: String,
    path: String,
    body: String,
}

/// Answers one request with `answer`. Returns the base URL and the request it got.
fn serve(answer: String) -> (String, mpsc::Receiver<Received>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut first = String::new();
        reader.read_line(&mut first).unwrap();
        let mut parts = first.split_whitespace();
        let method = parts.next().unwrap().to_string();
        let path = parts.next().unwrap().to_string();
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
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}",
            answer.len()
        );
        stream.write_all(response.as_bytes()).unwrap();
        sender
            .send(Received {
                method,
                path,
                body: String::from_utf8(body).unwrap(),
            })
            .unwrap();
    });
    (base, receiver)
}

/// Wraps one `result` object in a successful answer.
fn answer(result: Value) -> String {
    json!({
        "version": "0.1.20261220",
        "status_code": 20000,
        "status_message": "Ok.",
        "time": "1 sec.",
        "cost": 0.002,
        "tasks_count": 1,
        "tasks_error": 0,
        "tasks": [{
            "id": ID,
            "status_code": 20000,
            "status_message": "Ok.",
            "time": "1 sec.",
            "cost": 0.002,
            "result_count": 1,
            "path": ["v3", "serp", "google", "web_mode"],
            "data": {"api": "serp"},
            "result": [result]
        }]
    })
    .to_string()
}

fn client(base: &str) -> DataForSeoClient {
    DataForSeoClient::new("login", "password").with_base_url(base)
}

fn request() -> SerpApiGoogleWebModeTaskPostRequest {
    let mut request = SerpApiGoogleWebModeTaskPostRequest::new("albert einstein");
    request.location_code = Some(2840);
    request.language_code = Some("en".to_string());
    request
}

fn assert_get(received: Received, path: &str) {
    assert_eq!(received.method, "GET");
    assert_eq!(received.path, path);
}

fn assert_post(received: Received, path: &str) {
    assert_eq!(received.method, "POST");
    assert_eq!(received.path, path);
    let body: Value = serde_json::from_str(&received.body).unwrap();
    assert_eq!(
        body,
        json!([{"keyword": "albert einstein", "location_code": 2840, "language_code": "en"}])
    );
}

#[test]
fn request_sends_optional_fields_only_when_set() {
    let mut request = request();
    request.resolve_goto_urls = Some(false);
    request.remove_from_url = Some(vec!["srsltid".to_string()]);
    request.priority = Some(2);
    let body = serde_json::to_value(&request).unwrap();
    assert_eq!(
        body,
        json!({
            "keyword": "albert einstein",
            "location_code": 2840,
            "language_code": "en",
            "resolve_goto_urls": false,
            "remove_from_url": ["srsltid"],
            "priority": 2
        })
    );
}

#[test]
fn request_by_location_and_language_names_omits_the_codes() {
    let mut request = SerpApiGoogleWebModeTaskPostRequest::new("albert einstein");
    request.location_name = Some("London,England,United Kingdom".to_string());
    request.language_name = Some("English".to_string());
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "keyword": "albert einstein",
            "location_name": "London,England,United Kingdom",
            "language_name": "English"
        })
    );
}

#[tokio::test]
async fn live_advanced_posts_and_reads_organic_items() {
    let (base, received) = serve(ADVANCED.to_string());
    let response = client(&base)
        .serp()
        .google()
        .web_mode_live_advanced(vec![request()])
        .await
        .unwrap();
    assert_post(
        received.recv().unwrap(),
        "/v3/serp/google/web_mode/live/advanced",
    );

    let result = response.first_result().expect("one result");
    assert_eq!(result.keyword, "albert einstein");
    assert_eq!(result.pages_count, Some(1));
    match result.items() {
        [SerpApiGoogleOrganicItem::Organic(organic)] => {
            assert_eq!(organic.domain.as_deref(), Some("en.wikipedia.org"));
        }
        other => panic!("expected one organic item, got {other:?}"),
    }
}

#[tokio::test]
async fn live_regular_posts_and_reads_organic_items() {
    let (base, received) = serve(answer(json!({
        "keyword": "albert einstein",
        "type": "web_mode",
        "se_domain": "google.com",
        "location_code": 2840,
        "language_code": "en",
        "item_types": ["organic"],
        "pages_count": 1,
        "items_count": 1,
        "items": [{
            "type": "organic",
            "rank_group": 1,
            "rank_absolute": 1,
            "domain": "www.britannica.com",
            "title": "Albert Einstein | Biography",
            "url": "https://www.britannica.com/biography/Albert-Einstein"
        }]
    })));
    let response = client(&base)
        .serp()
        .google()
        .web_mode_live_regular(vec![request()])
        .await
        .unwrap();
    assert_post(
        received.recv().unwrap(),
        "/v3/serp/google/web_mode/live/regular",
    );

    let result = response.first_result().expect("one result");
    match result.items.as_deref() {
        Some([SerpApiGoogleOrganicItem::Organic(organic)]) => {
            assert_eq!(organic.domain.as_deref(), Some("www.britannica.com"));
        }
        other => panic!("expected one organic item, got {other:?}"),
    }
}

#[tokio::test]
async fn live_html_posts_and_reads_pages() {
    let (base, received) = serve(answer(json!({
        "keyword": "albert einstein",
        "type": "web_mode",
        "se_domain": "google.com",
        "location_code": 2840,
        "language_code": "en",
        "datetime": "2026-12-20 10:00:00 +00:00",
        "items_count": 1,
        "items": [{"page": 1, "date": "2026-12-20 10:00:00 +00:00", "html": "<html></html>"}]
    })));
    let response = client(&base)
        .serp()
        .google()
        .web_mode_live_html(vec![request()])
        .await
        .unwrap();
    assert_post(
        received.recv().unwrap(),
        "/v3/serp/google/web_mode/live/html",
    );

    let result = response.first_result().expect("one result");
    assert_eq!(result.items()[0].html, "<html></html>");
}

#[tokio::test]
async fn task_post_and_tasks_ready() {
    let (base, received) = serve(EMPTY.to_string());
    client(&base)
        .serp()
        .google()
        .web_mode_task_post(vec![request()])
        .await
        .unwrap();
    assert_post(
        received.recv().unwrap(),
        "/v3/serp/google/web_mode/task_post",
    );

    let (base, received) = serve(answer(json!({
        "id": ID,
        "se": "google",
        "se_type": "web_mode",
        "date_posted": "2026-12-20 10:00:00 +00:00",
        "tag": null,
        "endpoint_regular": format!("/v3/serp/google/web_mode/task_get/regular/{ID}"),
        "endpoint_advanced": format!("/v3/serp/google/web_mode/task_get/advanced/{ID}"),
        "endpoint_html": format!("/v3/serp/google/web_mode/task_get/html/{ID}")
    })));
    let response = client(&base)
        .serp()
        .google()
        .web_mode_tasks_ready()
        .await
        .unwrap();
    assert_get(
        received.recv().unwrap(),
        "/v3/serp/google/web_mode/tasks_ready",
    );
    let ready = response.first_result().expect("one ready task");
    assert_eq!(ready.se_type.as_deref(), Some("web_mode"));
    assert_eq!(
        ready.endpoint_advanced.as_deref(),
        Some(format!("/v3/serp/google/web_mode/task_get/advanced/{ID}").as_str())
    );
}

#[tokio::test]
async fn task_get_reads_each_result_format() {
    let (base, received) = serve(EMPTY.to_string());
    client(&base)
        .serp()
        .google()
        .web_mode_task_get_advanced(ID)
        .await
        .unwrap();
    assert_get(
        received.recv().unwrap(),
        &format!("/v3/serp/google/web_mode/task_get/advanced/{ID}"),
    );

    let (base, received) = serve(EMPTY.to_string());
    client(&base)
        .serp()
        .google()
        .web_mode_task_get_regular(ID)
        .await
        .unwrap();
    assert_get(
        received.recv().unwrap(),
        &format!("/v3/serp/google/web_mode/task_get/regular/{ID}"),
    );

    let (base, received) = serve(EMPTY.to_string());
    client(&base)
        .serp()
        .google()
        .web_mode_task_get_html(ID)
        .await
        .unwrap();
    assert_get(
        received.recv().unwrap(),
        &format!("/v3/serp/google/web_mode/task_get/html/{ID}"),
    );
}

#[tokio::test]
async fn task_get_sends_resolve_goto_urls_as_query() {
    let (base, received) = serve(EMPTY.to_string());
    client(&base)
        .serp()
        .google()
        .web_mode_task_get_advanced_with_resolve_goto_urls(ID, true)
        .await
        .unwrap();
    assert_get(
        received.recv().unwrap(),
        &format!("/v3/serp/google/web_mode/task_get/advanced/{ID}?resolve_goto_urls=true"),
    );

    let (base, received) = serve(EMPTY.to_string());
    client(&base)
        .serp()
        .google()
        .web_mode_task_get_regular_with_resolve_goto_urls(ID, false)
        .await
        .unwrap();
    assert_get(
        received.recv().unwrap(),
        &format!("/v3/serp/google/web_mode/task_get/regular/{ID}?resolve_goto_urls=false"),
    );
}
