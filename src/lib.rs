//! Demio API v1 client for Laravel for Rust: webinar events and dates, registrations and
//! participants.

use std::fmt;
use std::time::Duration;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `DEMIO_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemioConfig {
    /// `DEMIO_API_KEY`, sent as `Api-Key`.
    pub api_key: String,
    /// `DEMIO_API_SECRET`, sent as `Api-Secret`.
    pub api_secret: String,
    /// `DEMIO_BASE_URL`, default `https://my.demio.com/api/v1`.
    pub base_url: String,
    /// `DEMIO_TIMEOUT` (seconds), default 8.
    pub timeout: Duration,
}

impl Default for DemioConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            api_secret: String::new(),
            base_url: "https://my.demio.com/api/v1".into(),
            timeout: Duration::from_secs(8),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum DemioError {
    /// Demio answered 401: check `DEMIO_API_KEY` and `DEMIO_API_SECRET`.
    Authentication,
    /// Demio refused the call: its `message` (or `error`), the HTTP status and the whole body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for DemioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Authentication => f.write_str(
                "Demio API authentication failed. Check the DEMIO_API_KEY and DEMIO_API_SECRET credentials.",
            ),
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Demio request failed: {error}"),
        }
    }
}

impl std::error::Error for DemioError {}

pub type Result<T> = std::result::Result<T, DemioError>;

/// A registration for [`Demio::register`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registration {
    pub event_id: String,
    pub name: String,
    pub email: String,
    /// A specific session; the event's next one otherwise.
    pub date_id: Option<String>,
    pub ref_url: Option<String>,
}

/// Demio API v1 client.
#[derive(Debug, Clone, Default)]
pub struct Demio {
    config: DemioConfig,
}

fn list(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        Value::Object(map) => map.into_iter().map(|(_, v)| v).collect(),
        _ => Vec::new(),
    }
}

#[allow(clippy::missing_errors_doc)]
impl Demio {
    #[must_use]
    pub fn new(config: DemioConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .timeout(self.config.timeout)
            .accept_json()
            .header("Api-Key", &self.config.api_key)
            .header("Api-Secret", &self.config.api_secret);
        let response = request(pending).send().await.map_err(DemioError::Http)?;
        let status = response.status().as_u16();
        if status == 401 {
            return Err(DemioError::Authentication);
        }
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let message = body["message"]
                .as_str()
                .or_else(|| body["error"].as_str())
                .map_or_else(
                    || format!("Demio API error (HTTP {status})."),
                    str::to_owned,
                );
            return Err(DemioError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        let query = query.to_vec();
        self.send(|r| r.get(path).query(query)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.post(path).json(body)).await
    }

    /// Checks the credentials.
    pub async fn ping(&self) -> Result<Value> {
        self.get("/ping", &[]).await
    }

    /// Events, optionally of one `type` (`upcoming`, `past`, `automated`).
    pub async fn events(&self, kind: Option<&str>) -> Result<Vec<Value>> {
        let query: Vec<_> = kind.map(|k| ("type", k.to_owned())).into_iter().collect();
        self.get("/events", &query).await.map(list)
    }

    pub async fn event(&self, event_id: &str) -> Result<Value> {
        self.get(&format!("/event/{event_id}"), &[]).await
    }

    pub async fn event_date(&self, event_id: &str, date_id: &str) -> Result<Value> {
        self.get(&format!("/event/{event_id}/date/{date_id}"), &[])
            .await
    }

    pub async fn register(&self, registration: &Registration) -> Result<Value> {
        let mut body = json!({
            "id": registration.event_id,
            "name": registration.name,
            "email": registration.email,
        });
        if let Some(date_id) = &registration.date_id {
            body["date_id"] = json!(date_id);
        }
        if let Some(ref_url) = &registration.ref_url {
            body["ref_url"] = json!(ref_url);
        }
        self.post("/event/register", body).await
    }

    /// Participants of a session.
    pub async fn participants(&self, date_id: &str) -> Result<Vec<Value>> {
        self.get(&format!("/date/{date_id}/participants"), &[])
            .await
            .map(list)
    }
}

/// Reads `DEMIO_*` and registers a shared [`Demio`] (`Inject<Demio>`).
pub struct DemioServiceProvider;

impl ServiceProvider for DemioServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = DemioConfig::default();
        config.set(DemioConfig {
            api_key: env.get("DEMIO_API_KEY").unwrap_or_default(),
            api_secret: env.get("DEMIO_API_SECRET").unwrap_or_default(),
            base_url: env
                .get::<String>("DEMIO_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
            timeout: env
                .get::<u64>("DEMIO_TIMEOUT")
                .map_or(defaults.timeout, Duration::from_secs),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<DemioConfig>().clone();
        app.instance(Demio::new(config));
    }
}
