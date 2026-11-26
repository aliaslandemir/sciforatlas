use futures_util::StreamExt;
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};
type Gate = Arc<tokio::sync::Mutex<tokio::time::Instant>>;
static GATES: OnceLock<Mutex<HashMap<String, Gate>>> = OnceLock::new();
pub struct Http {
    client: reqwest::Client,
}
fn gate(host: &str) -> Result<Gate, String> {
    let mut gates = GATES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .map_err(|_| "Provider pacing unavailable.")?;
    Ok(gates
        .entry(host.to_owned())
        .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(tokio::time::Instant::now())))
        .clone())
}
fn retry_delay(status: u16, retry_after: Option<&str>, attempt: u32) -> Option<Duration> {
    if attempt >= 2 || ![429, 500, 502, 503, 504].contains(&status) {
        return None;
    }
    let seconds = retry_after
        .and_then(|v| {
            v.parse::<u64>().ok().or_else(|| {
                chrono::DateTime::parse_from_rfc2822(v).ok().map(|date| {
                    (date.with_timezone(&chrono::Utc) - chrono::Utc::now())
                        .num_seconds()
                        .max(0) as u64
                })
            })
        })
        .unwrap_or(1 << attempt);
    // Never retry sooner than requested; long cooldowns are left to the user.
    if seconds > 30 {
        None
    } else {
        Some(Duration::from_secs(seconds.max(1)))
    }
}
impl Http {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            client: reqwest::Client::builder()
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(30))
                .user_agent(concat!("sciforatlas/", env!("CARGO_PKG_VERSION")))
                .build()
                .map_err(|_| "Cannot initialize HTTPS client.".to_string())?,
        })
    }
    pub async fn get(&self, url: reqwest::Url) -> Result<Value, String> {
        tokio::time::timeout(Duration::from_secs(95), self.get_bounded(url, None))
            .await
            .map_err(|_| {
                "Provider request timed out, including retry waits. Try again later.".to_string()
            })?
    }
    pub async fn get_budgeted(
        &self,
        url: reqwest::Url,
        remaining: &std::sync::atomic::AtomicU32,
    ) -> Result<Value, String> {
        tokio::time::timeout(
            Duration::from_secs(95),
            self.get_bounded(url, Some(remaining)),
        )
        .await
        .map_err(|_| "Citation request deadline reached.".to_string())?
    }
    async fn get_bounded(
        &self,
        url: reqwest::Url,
        remaining: Option<&std::sync::atomic::AtomicU32>,
    ) -> Result<Value, String> {
        let host = url.host_str().ok_or("Provider host missing.")?.to_owned();
        if url.scheme() != "https"
            || ![
                "api.openalex.org",
                "api.crossref.org",
                "www.ebi.ac.uk",
                "api.datacite.org",
                "zenodo.org",
            ]
            .contains(&host.as_str())
        {
            return Err("Unsupported provider endpoint.".into());
        }
        let gate = gate(&host)?;
        // Per-host concurrency of one, shared across discovery and research clients.
        let mut next = gate.lock().await;
        for attempt in 0..3 {
            tokio::time::sleep_until(*next).await;
            *next = tokio::time::Instant::now() + Duration::from_secs(1);
            let mut request = self.client.get(url.clone());
            if let Some(value) = crate::credentials::authorization(&host)? {
                request = request.header(
                    if host == "api.crossref.org" {
                        "crossref-api-key"
                    } else {
                        "authorization"
                    },
                    value,
                );
            }
            if let Some(remaining) = remaining {
                remaining
                    .try_update(
                        std::sync::atomic::Ordering::SeqCst,
                        std::sync::atomic::Ordering::SeqCst,
                        |n| n.checked_sub(1),
                    )
                    .map_err(|_| "API request budget exhausted.".to_string())?;
            }
            let response = match request.send().await {
                Ok(response) => response,
                Err(error) if attempt < 2 && (error.is_connect() || error.is_timeout()) => {
                    *next = tokio::time::Instant::now() + Duration::from_secs(1 << attempt);
                    continue;
                }
                Err(_) => return Err(format!("Cannot reach {host}. Check your connection.")),
            };
            let status = response.status().as_u16();
            if !response.status().is_success() {
                // Preserve long server cooldowns across future requests, not just this retry loop.
                if let Some(seconds) = response
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                {
                    *next =
                        tokio::time::Instant::now() + Duration::from_secs(seconds.clamp(1, 86400));
                }
                if let Some(delay) = retry_delay(
                    status,
                    response
                        .headers()
                        .get("retry-after")
                        .and_then(|v| v.to_str().ok()),
                    attempt,
                ) {
                    *next = tokio::time::Instant::now() + delay;
                    continue;
                }
                return Err(format!("{host}: HTTP {status}. Check query/API access in Settings; retry later for rate limits or server errors."));
            }
            let mut bytes = Vec::new();
            let mut stream = response.bytes_stream();
            while let Some(chunk) = stream.next().await {
                let chunk = chunk.map_err(|_| format!("{host}: interrupted response."))?;
                if bytes.len() + chunk.len() > 12 * 1024 * 1024 {
                    return Err(format!("{host}: response exceeds 12 MiB."));
                }
                bytes.extend_from_slice(&chunk);
            }
            return serde_json::from_slice(&bytes)
                .map_err(|_| format!("{host}: invalid JSON response."));
        }
        Err(format!("{host}: retry limit reached."))
    }
}
pub fn string(v: &Value) -> Option<String> {
    v.as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
}
pub fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retries_transient_errors_with_bounded_server_cooldown() {
        assert_eq!(retry_delay(429, Some("8"), 0), Some(Duration::from_secs(8)));
        assert_eq!(retry_delay(503, None, 1), Some(Duration::from_secs(2)));
        assert_eq!(retry_delay(429, Some("3600"), 0), None);
        assert_eq!(retry_delay(401, None, 0), None);
        assert_eq!(retry_delay(503, None, 2), None);
    }
    #[tokio::test]
    async fn rejects_arbitrary_hosts_before_accessing_credentials() {
        assert!(Http::new()
            .unwrap()
            .get(reqwest::Url::parse("https://example.com/").unwrap())
            .await
            .is_err());
    }
    #[tokio::test]
    async fn exhausted_citation_budget_prevents_an_http_attempt() {
        let remaining = std::sync::atomic::AtomicU32::new(0);
        let error = Http::new()
            .unwrap()
            .get_budgeted(
                reqwest::Url::parse("https://api.openalex.org/works/W1").unwrap(),
                &remaining,
            )
            .await
            .unwrap_err();
        assert_eq!(error, "API request budget exhausted.");
        assert_eq!(remaining.load(std::sync::atomic::Ordering::SeqCst), 0);
    }
}
