//! `resolve_goto_urls` and `resolve_poisoned_results` on Google SERP requests, checked
//! offline against a local mock server.

use data_for_seo::{
    DataForSeoClient, SerpApiGoogleLocalFinderTaskPostRequest, SerpApiGoogleNewsTaskPostRequest,
    SerpApiGoogleOrganicTaskPostRequest, SerpApiGoogleSearchByImageTaskPostRequest,
};
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc;

const EMPTY: &str = r#"{"version":"0.1.20261122","status_code":20000,"status_message":"Ok.","time":"0 sec.","cost":0,"tasks_count":0,"tasks_error":0,"tasks":[]}"#;

/// Answers one GET with an empty task list. Returns the base URL and the request path it got.
fn serve() -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut first = String::new();
        reader.read_line(&mut first).unwrap();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
        }
        let answer = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{EMPTY}",
            EMPTY.len()
        );
        stream.write_all(answer.as_bytes()).unwrap();
        sender
            .send(first.split_whitespace().nth(1).unwrap().to_string())
            .unwrap();
    });
    (base, receiver)
}

fn client(base: &str) -> DataForSeoClient {
    DataForSeoClient::new("login", "password").with_base_url(base)
}

#[test]
fn organic_request_sends_resolve_flags_only_when_set() {
    let mut request = SerpApiGoogleOrganicTaskPostRequest::new("en".to_string(), 2840);
    request.keyword = "seo".to_string();
    let unset = serde_json::to_value(&request).unwrap();
    assert!(unset.get("resolve_goto_urls").is_none());
    assert!(unset.get("resolve_poisoned_results").is_none());

    request.resolve_goto_urls = Some(false);
    request.resolve_poisoned_results = Some(true);
    let set = serde_json::to_value(&request).unwrap();
    assert_eq!(set["resolve_goto_urls"], json!(false));
    assert_eq!(set["resolve_poisoned_results"], json!(true));
}

#[test]
fn news_local_finder_and_search_by_image_requests_send_resolve_goto_urls() {
    let mut news = SerpApiGoogleNewsTaskPostRequest::new("en".to_string(), 2840);
    news.resolve_goto_urls = Some(true);
    let mut local_finder = SerpApiGoogleLocalFinderTaskPostRequest::new("en".to_string(), 2840);
    local_finder.resolve_goto_urls = Some(true);
    let mut search_by_image = SerpApiGoogleSearchByImageTaskPostRequest::new(
        "https://example.com/a.png",
        "en".to_string(),
        2840,
    );
    search_by_image.resolve_goto_urls = Some(true);

    for body in [
        serde_json::to_value(&news).unwrap(),
        serde_json::to_value(&local_finder).unwrap(),
        serde_json::to_value(&search_by_image).unwrap(),
    ] {
        assert_eq!(body["resolve_goto_urls"], json!(true));
    }
}

#[tokio::test]
async fn task_get_sends_resolve_goto_urls_as_query() {
    let id = "11111111-1111-1111-1111-111111111111";

    let (base, path) = serve();
    client(&base)
        .serp()
        .google()
        .organic_task_get_advanced_with_resolve_goto_urls(id, true)
        .await
        .unwrap();
    assert_eq!(
        path.recv().unwrap(),
        format!("/v3/serp/google/organic/task_get/advanced/{id}?resolve_goto_urls=true")
    );

    let (base, path) = serve();
    client(&base)
        .serp()
        .google()
        .organic_task_get_regular_with_resolve_goto_urls(id, false)
        .await
        .unwrap();
    assert_eq!(
        path.recv().unwrap(),
        format!("/v3/serp/google/organic/task_get/regular/{id}?resolve_goto_urls=false")
    );

    let (base, path) = serve();
    client(&base)
        .serp()
        .google()
        .news_task_get_advanced_with_resolve_goto_urls(id, true)
        .await
        .unwrap();
    assert_eq!(
        path.recv().unwrap(),
        format!("/v3/serp/google/news/task_get/advanced/{id}?resolve_goto_urls=true")
    );

    let (base, path) = serve();
    client(&base)
        .serp()
        .google()
        .local_finder_task_get_advanced_with_resolve_goto_urls(id, true)
        .await
        .unwrap();
    assert_eq!(
        path.recv().unwrap(),
        format!("/v3/serp/google/local_finder/task_get/advanced/{id}?resolve_goto_urls=true")
    );

    let (base, path) = serve();
    client(&base)
        .serp()
        .google()
        .search_by_image_task_get_advanced_with_resolve_goto_urls(id, true)
        .await
        .unwrap();
    assert_eq!(
        path.recv().unwrap(),
        format!("/v3/serp/google/search_by_image/task_get/advanced/{id}?resolve_goto_urls=true")
    );
}
