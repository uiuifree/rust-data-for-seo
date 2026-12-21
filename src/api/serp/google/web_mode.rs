use crate::entity::{
    SerpApiGoogleOrganicTaskAdvanced, SerpApiGoogleOrganicTaskRegular, SerpApiHtmlItem,
    SerpApiSearchResult,
};
use crate::{DataForSeoApiResponse, SerpApiGoogle, SerpApiTaskReadyResult};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Google Web Mode SERP endpoint: results of the "Web" tab of Google, which hold only `organic` items.
/// <https://docs.dataforseo.com/v3/serp/google/web_mode/overview/>
impl SerpApiGoogle<'_> {
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/task_post/>
    pub async fn web_mode_task_post(
        &self,
        data: Vec<SerpApiGoogleWebModeTaskPostRequest>,
    ) -> DataForSeoApiResponse<Value> {
        self.client
            .http_post("/v3/serp/google/web_mode/task_post", &data)
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/tasks_ready/>
    pub async fn web_mode_tasks_ready(&self) -> DataForSeoApiResponse<SerpApiTaskReadyResult> {
        self.client
            .http_get("/v3/serp/google/web_mode/tasks_ready")
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/task_get/advanced/>
    pub async fn web_mode_task_get_advanced(
        &self,
        id: &str,
    ) -> DataForSeoApiResponse<SerpApiGoogleOrganicTaskAdvanced> {
        self.client
            .http_get(&format!("/v3/serp/google/web_mode/task_get/advanced/{id}"))
            .await
    }
    /// Same as [`Self::web_mode_task_get_advanced`], with `resolve_goto_urls` sent as a query parameter to
    /// resolve goto redirect URLs of a high-priority task posted without it.
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/task_get/advanced/>
    pub async fn web_mode_task_get_advanced_with_resolve_goto_urls(
        &self,
        id: &str,
        resolve_goto_urls: bool,
    ) -> DataForSeoApiResponse<SerpApiGoogleOrganicTaskAdvanced> {
        self.client
            .http_get(&format!(
                "/v3/serp/google/web_mode/task_get/advanced/{id}?resolve_goto_urls={resolve_goto_urls}"
            ))
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/task_get/regular/>
    pub async fn web_mode_task_get_regular(
        &self,
        id: &str,
    ) -> DataForSeoApiResponse<SerpApiGoogleOrganicTaskRegular> {
        self.client
            .http_get(&format!("/v3/serp/google/web_mode/task_get/regular/{id}"))
            .await
    }
    /// Same as [`Self::web_mode_task_get_regular`], with `resolve_goto_urls` sent as a query parameter to
    /// resolve goto redirect URLs of a high-priority task posted without it.
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/task_get/regular/>
    pub async fn web_mode_task_get_regular_with_resolve_goto_urls(
        &self,
        id: &str,
        resolve_goto_urls: bool,
    ) -> DataForSeoApiResponse<SerpApiGoogleOrganicTaskRegular> {
        self.client
            .http_get(&format!(
                "/v3/serp/google/web_mode/task_get/regular/{id}?resolve_goto_urls={resolve_goto_urls}"
            ))
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/task_get/html/>
    pub async fn web_mode_task_get_html(
        &self,
        id: &str,
    ) -> DataForSeoApiResponse<SerpApiSearchResult<SerpApiHtmlItem>> {
        self.client
            .http_get(&format!("/v3/serp/google/web_mode/task_get/html/{id}"))
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/live/advanced/>
    pub async fn web_mode_live_advanced(
        &self,
        data: Vec<SerpApiGoogleWebModeTaskPostRequest>,
    ) -> DataForSeoApiResponse<SerpApiGoogleOrganicTaskAdvanced> {
        self.client
            .http_post("/v3/serp/google/web_mode/live/advanced", &data)
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/live/regular/>
    pub async fn web_mode_live_regular(
        &self,
        data: Vec<SerpApiGoogleWebModeTaskPostRequest>,
    ) -> DataForSeoApiResponse<SerpApiGoogleOrganicTaskRegular> {
        self.client
            .http_post("/v3/serp/google/web_mode/live/regular", &data)
            .await
    }
    /// <https://docs.dataforseo.com/v3/serp/google/web_mode/live/html/>
    pub async fn web_mode_live_html(
        &self,
        data: Vec<SerpApiGoogleWebModeTaskPostRequest>,
    ) -> DataForSeoApiResponse<SerpApiSearchResult<SerpApiHtmlItem>> {
        self.client
            .http_post("/v3/serp/google/web_mode/live/html", &data)
            .await
    }
}

/// Request body for Google Web Mode task_post / live.
/// Fields marked "Task Post only", "Live Advanced and Regular only" etc. are not accepted by the other endpoints.
/// See <https://docs.dataforseo.com/v3/serp/google/web_mode/task_post/>.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct SerpApiGoogleWebModeTaskPostRequest {
    /// Search term.
    pub keyword: String,
    /// Direct URL of the search query; replaces the keyword, location and language fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Task execution priority: 1 (normal) or 2 (high). Task Post only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    /// Resolves goto redirect URLs in the SERP. In Task Post it defaults to `true` for priority 1 tasks and
    /// `false` for priority 2 tasks; in Live it defaults to `false`. Adds up to 40 seconds to the turnaround time.
    /// Not accepted by Live HTML.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolve_goto_urls: Option<bool>,
    /// Number of results in the SERP (default: 10; max: 700 for Task Post, 200 for Live).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<i32>,
    /// Number of SERP pages to crawl (max: 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_crawl_pages: Option<i32>,
    /// Full location name (e.g. "London,England,United Kingdom").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_name: Option<String>,
    /// DataForSEO location code; required unless `location_name` or `location_coordinate` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_code: Option<i32>,
    /// GPS coordinates ("latitude,longitude,radius"; radius in millimeters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_coordinate: Option<String>,
    /// Full language name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_name: Option<String>,
    /// Language code; required unless `language_name` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// Search-engine domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub se_domain: Option<String>,
    /// Device type (`desktop` or `mobile`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// Device operating system.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    /// `true` (default) nests `related_result` in its parent organic result; `false` returns it as a separate result.
    /// Not accepted by Live HTML.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_organic_results: Option<bool>,
    /// Calculates pixel rankings for SERP elements in advanced results. Task Post and Live Advanced only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculate_rectangles: Option<bool>,
    /// Browser screen width, for `calculate_rectangles`. Task Post and Live Advanced only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_screen_width: Option<i32>,
    /// Browser screen height, for `calculate_rectangles`. Task Post and Live Advanced only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_screen_height: Option<i32>,
    /// Browser screen resolution ratio, for `calculate_rectangles`. Task Post and Live Advanced only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_screen_resolution_ratio: Option<i32>,
    /// Domain, subdomain or page whose results to return (`*` wildcards allowed). Live Advanced and Regular only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Additional parameters of the search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_param: Option<String>,
    /// Parameters to remove from URLs in the result (up to 10). Task Post and Live Advanced only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_from_url: Option<Vec<String>>,
    /// User-defined identifier echoed back on the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// URL to send the results to. Task Post only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postback_url: Option<String>,
    /// Result format sent to `postback_url`. Task Post only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postback_data: Option<String>,
    /// URL to notify when the task completes. Task Post only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pingback_url: Option<String>,
}

impl SerpApiGoogleWebModeTaskPostRequest {
    /// Creates a request for the given keyword. Set a location and a language before sending.
    pub fn new<T: Into<String>>(keyword: T) -> Self {
        SerpApiGoogleWebModeTaskPostRequest {
            keyword: keyword.into(),
            ..Default::default()
        }
    }
}
