//! Entity models for the Appendix API domain.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Account information returned by the User Data endpoint.
/// See <https://docs.dataforseo.com/v3/appendix/user_data/>.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AppendixApiUserData {
    /// Account login.
    pub login: Option<String>,
    /// Time zone configured for the account.
    pub timezone: Option<String>,
    /// API rate limits and usage statistics.
    pub rates: Option<AppendixApiUserDataRates>,
    /// Deposited funds, remaining balance, and spending statistics.
    pub money: Option<AppendixApiUserDataMoney>,
    /// Pricing per API/function/priority; keys are dynamic, kept as raw JSON.
    pub price: Option<Value>,
    /// Expiry of the Backlinks API subscription, UTC; `None` when inactive.
    pub backlinks_subscription_expiry_date: Option<String>,
    /// Expiry of the LLM Mentions subscription, UTC; `None` when inactive.
    pub llm_mentions_subscription_expiry_date: Option<String>,
}

/// API rate limits and usage statistics.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AppendixApiUserDataRates {
    /// Limits per time grouping (`day`, `minute`); keys are dynamic, kept as raw JSON.
    pub limits: Option<Value>,
    /// Usage statistics per time grouping and function; keys are dynamic, kept as raw JSON.
    pub statistics: Option<Value>,
}

/// Deposited funds, remaining balance, and spending statistics.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AppendixApiUserDataMoney {
    /// Total funds deposited into the account, USD.
    pub total: Option<f64>,
    /// Remaining account balance, USD.
    pub balance: Option<f64>,
    /// Cost thresholds per time grouping; keys are dynamic, kept as raw JSON.
    pub limits: Option<Value>,
    /// Spending breakdown per function; keys are dynamic, kept as raw JSON.
    pub statistics: Option<Value>,
}

/// One goto redirect URL and the destination it points to.
/// See <https://docs.dataforseo.com/v3/appendix/goto_url_converter/>.
#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct AppendixApiGotoUrlConverterResult {
    /// The goto redirect URL sent in the request.
    pub goto: Option<String>,
    /// Destination URL; `None` when the redirect cannot be resolved (e.g. an expired link).
    pub url: Option<String>,
}

/// An API error code.
/// See <https://docs.dataforseo.com/v3/appendix/errors/>.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize, Clone)]
pub struct AppendixApiError {
    /// Error code.
    pub code: Option<i32>,
    /// Error message.
    pub message: Option<String>,
}

/// Status of one API.
/// See <https://docs.dataforseo.com/v3/appendix/status/>.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize, Clone)]
pub struct AppendixApiStatus {
    /// API name.
    pub api: Option<String>,
    /// Current status.
    pub status: Option<String>,
    /// Status of the API's endpoints.
    pub endpoints: Option<Vec<AppendixApiEndpointStatus>>,
}

/// Status of one API endpoint type.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize, Clone)]
pub struct AppendixApiEndpointStatus {
    /// Endpoint name.
    pub endpoint: Option<String>,
    /// Current status.
    pub status: Option<String>,
}
