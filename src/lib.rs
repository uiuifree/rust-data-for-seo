//! Rust client for the [DataForSEO API v3](https://docs.dataforseo.com/v3/).
//!
//! # Quick start
//!
//! ```no_run
//! use data_for_seo::DataForSeoClient;
//!
//! # async fn example() -> Result<(), data_for_seo::error::DataForSeoError> {
//! let client = DataForSeoClient::new("login", "password");
//! let response = client.backlinks().summary(vec![
//!     data_for_seo::BacklinksApiSummaryPost::new("https://example.com/"),
//! ]).await?;
//! for result in response.results() {
//!     println!("{:?}", result);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! The client is organized by API domain, mirroring the structure of the
//! DataForSEO documentation:
//!
//! - [`DataForSeoClient::serp`] — SERP API (Google, Bing, YouTube, ...)
//! - [`DataForSeoClient::keywords_data`] — Keywords Data API
//! - [`DataForSeoClient::dataforseo_labs`] — DataForSEO Labs API
//! - [`DataForSeoClient::backlinks`] — Backlinks API
//! - [`DataForSeoClient::on_page`] — OnPage API
//! - [`DataForSeoClient::domain_analytics`] — Domain Analytics API
//! - [`DataForSeoClient::content_analysis`] — Content Analysis API
//! - [`DataForSeoClient::content_generation`] — Content Generation API
//! - [`DataForSeoClient::merchant`] — Merchant API
//! - [`DataForSeoClient::app_data`] — App Data API
//! - [`DataForSeoClient::business_data`] — Business Data API
//! - [`DataForSeoClient::ai_optimization`] — AI Optimization API
//! - [`DataForSeoClient::appendix`] — Appendix (account data)
//!
//! # Response handling
//!
//! Every typed call returns [`DataForSeoApiResponse`], whose success value wraps the
//! standard DataForSEO envelope. Use [`DataForSeoApiResponseData::results`],
//! [`DataForSeoApiResponseData::tasks`], or
//! [`DataForSeoApiResponseData::first_result`] to reach the payload without
//! unwrapping nested `Option`s.
//!
//! [`DataForSeoClient::get_raw`] and [`DataForSeoClient::post_raw`] call any path and
//! return the whole answer as `serde_json::Value` instead.
//!
//! # Sandbox
//!
//! [`DataForSeoClient::sandbox`] switches the client to the free
//! [sandbox environment](https://docs.dataforseo.com/v3/appendix/sandbox/),
//! which returns mock data for most endpoints.

#![warn(missing_docs)]

mod api;
pub mod entity;
pub mod error;
pub use api::*;
pub use entity::*;

use crate::error::{
    DataForSeoApiError, DataForSeoError, DataForSeoHttpError, DataForSeoSystemError,
};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use serde_json::Value;

/// Production API endpoint.
pub const DEFAULT_BASE_URL: &str = "https://api.dataforseo.com";
/// Sandbox endpoint — free of charge, returns mock data.
/// See <https://docs.dataforseo.com/v3/appendix/sandbox/>.
pub const SANDBOX_BASE_URL: &str = "https://sandbox.dataforseo.com";

/// Entry point for all DataForSEO API calls.
///
/// Holds a shared [`reqwest::Client`] (connection pool) and the Basic-auth
/// token. Cloning is cheap and clones share the connection pool.
///
/// The [`Debug`] output redacts the Basic-auth token so that logging the
/// client never exposes the API login and password.
#[derive(Clone)]
pub struct DataForSeoClient {
    http: reqwest::Client,
    base_url: String,
    token: String,
}

impl DataForSeoClient {
    /// Creates a client authenticated with the given API login and password.
    pub fn new<L: Into<String>, P: Into<String>>(login: L, password: P) -> DataForSeoClient {
        DataForSeoClient {
            http: reqwest::Client::new(),
            base_url: DEFAULT_BASE_URL.to_string(),
            token: BASE64_STANDARD.encode(format!("{}:{}", login.into(), password.into())),
        }
    }

    /// Creates a client from the `DATAFORSEO_LOGIN` and `DATAFORSEO_PASSWORD`
    /// environment variables.
    ///
    /// Returns an error naming the missing variable when either is not set.
    pub fn from_env() -> Result<DataForSeoClient, DataForSeoError> {
        let login = std::env::var("DATAFORSEO_LOGIN")
            .map_err(|_| DataForSeoSystemError::new("DATAFORSEO_LOGIN is not set"))?;
        let password = std::env::var("DATAFORSEO_PASSWORD")
            .map_err(|_| DataForSeoSystemError::new("DATAFORSEO_PASSWORD is not set"))?;
        Ok(DataForSeoClient::new(login, password))
    }

    /// Overrides the base URL (e.g. [`SANDBOX_BASE_URL`]).
    pub fn with_base_url<T: Into<String>>(mut self, base_url: T) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    /// Switches the client to the free sandbox environment.
    pub fn sandbox(self) -> Self {
        self.with_base_url(SANDBOX_BASE_URL)
    }

    /// Replaces the underlying HTTP client (to customize timeouts, proxies, ...).
    pub fn with_http_client(mut self, http: reqwest::Client) -> Self {
        self.http = http;
        self
    }
}

impl std::fmt::Debug for DataForSeoClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataForSeoClient")
            .field("http", &self.http)
            .field("base_url", &self.base_url)
            .field("token", &"<redacted>")
            .finish()
    }
}

/// Result alias returned by every typed API method.
pub type DataForSeoApiResponse<R> = Result<entity::DataForSeoApiResponseData<R>, DataForSeoError>;

impl DataForSeoClient {
    fn endpoint(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Reads the body as JSON. A body that is not JSON is an `Http` error, and an HTTP error
    /// status with a JSON body is an `Api` error.
    async fn read_value(response: reqwest::Response) -> Result<Value, DataForSeoError> {
        let status = response.status().as_u16();
        let body = match response.text().await {
            Ok(v) => v,
            Err(e) => return Err(DataForSeoHttpError::new(status, e.to_string()).into()),
        };

        let value = match serde_json::from_str::<Value>(&body) {
            Ok(v) => v,
            Err(_) => return Err(DataForSeoHttpError::new(status, body).into()),
        };

        if status >= 400 {
            return Err(DataForSeoApiError::from_envelope(status, &value, body).into());
        }
        Ok(value)
    }

    async fn read_response<R>(response: reqwest::Response) -> DataForSeoApiResponse<R>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        let value = Self::read_value(response).await?;

        match serde_json::from_value::<entity::DataForSeoApiResponseData<R>>(value.clone()) {
            Ok(v) => Ok(v),
            Err(e) => Err(DataForSeoSystemError::new(format!(
                "failed to deserialize response: {e} body={value}"
            ))
            .into()),
        }
    }

    /// A path that does not start with `/` would be joined to the host of the base URL.
    fn check_path(path: &str) -> Result<(), DataForSeoError> {
        if path.starts_with('/') {
            return Ok(());
        }
        Err(DataForSeoSystemError::new(format!("path must start with '/': {path:?}")).into())
    }

    fn get_request(&self, path: &str) -> reqwest::RequestBuilder {
        self.http
            .get(self.endpoint(path))
            .header("Authorization", format!("Basic {}", self.token))
    }

    fn post_request<P: serde::Serialize + ?Sized>(
        &self,
        path: &str,
        body: &P,
    ) -> reqwest::RequestBuilder {
        self.http
            .post(self.endpoint(path))
            .header("Authorization", format!("Basic {}", self.token))
            .json(body)
    }

    async fn send(request: reqwest::RequestBuilder) -> Result<reqwest::Response, DataForSeoError> {
        request
            .send()
            .await
            .map_err(|e| DataForSeoSystemError::new(format!("request failed: {e}")).into())
    }

    pub(crate) async fn http_get<R>(&self, path: &str) -> DataForSeoApiResponse<R>
    where
        R: for<'de> serde::Deserialize<'de>,
    {
        Self::read_response(Self::send(self.get_request(path)).await?).await
    }

    pub(crate) async fn http_post<P, R>(&self, path: &str, body: &P) -> DataForSeoApiResponse<R>
    where
        P: serde::Serialize,
        R: for<'de> serde::Deserialize<'de>,
    {
        Self::read_response(Self::send(self.post_request(path, body)).await?).await
    }

    /// Sends a GET to `path` (such as `/v3/appendix/user_data`) and returns the whole answer
    /// as JSON, so fields this crate has no type for are kept. The text itself is not kept:
    /// object keys come back sorted and numbers are read as `serde_json` reads them.
    ///
    /// An HTTP error status is an error, as for the typed methods. A `200` answer is returned
    /// even when its `status_code` or a task's `status_code` reports an error: check them in
    /// the JSON.
    ///
    /// `path` must start with `/`; otherwise a `System` error is returned and nothing is sent,
    /// so the credentials cannot go to another host.
    pub async fn get_raw(&self, path: &str) -> Result<Value, DataForSeoError> {
        Self::check_path(path)?;
        Self::read_value(Self::send(self.get_request(path)).await?).await
    }

    /// Sends a POST of `body` as JSON to `path` (such as `/v3/serp/google/organic/task_post`)
    /// and returns the whole answer as JSON. `path`, the answer and errors are as in
    /// [`DataForSeoClient::get_raw`].
    pub async fn post_raw<P: serde::Serialize + ?Sized>(
        &self,
        path: &str,
        body: &P,
    ) -> Result<Value, DataForSeoError> {
        Self::check_path(path)?;
        Self::read_value(Self::send(self.post_request(path, body)).await?).await
    }
}
