//! Credentials never cross IPC on reads. Activation is explicit for each app session.
use reqwest::header::HeaderValue;
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};
#[cfg(feature = "desktop")]
static VAULT: Mutex<()> = Mutex::new(());
static ACTIVE: OnceLock<Mutex<HashMap<String, HeaderValue>>> = OnceLock::new();
fn active() -> &'static Mutex<HashMap<String, HeaderValue>> {
    ACTIVE.get_or_init(|| Mutex::new(HashMap::new()))
}
pub fn validate_provider(provider: &str) -> Result<(), String> {
    if ["OpenAlex", "Crossref"].contains(&provider) {
        Ok(())
    } else {
        Err("Credentials are supported only for OpenAlex and Crossref.".into())
    }
}
#[cfg(any(feature = "desktop", test))]
fn header(secret: &str) -> Result<HeaderValue, String> {
    if secret.is_empty() || secret.len() > 1024 || !secret.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("API key must contain 1–1,024 printable characters without spaces.".into());
    }
    let mut value = HeaderValue::from_str(&format!("Bearer {secret}"))
        .map_err(|_| "Invalid API key.".to_string())?;
    value.set_sensitive(true);
    Ok(value)
}
pub fn authorization(host: &str) -> Result<Option<HeaderValue>, String> {
    let provider = match host {
        "api.openalex.org" => "OpenAlex",
        "api.crossref.org" => "Crossref",
        _ => return Ok(None),
    };
    Ok(active()
        .lock()
        .map_err(|_| "Credential lock unavailable.")?
        .get(provider)
        .cloned())
}
#[derive(serde::Serialize)]
pub struct CredentialStatus {
    pub provider: String,
    pub active: bool,
}
pub fn statuses() -> Result<Vec<CredentialStatus>, String> {
    let keys = active()
        .lock()
        .map_err(|_| "Credential lock unavailable.")?;
    Ok(["OpenAlex", "Crossref"]
        .into_iter()
        .map(|p| CredentialStatus {
            provider: p.into(),
            active: keys.contains_key(p),
        })
        .collect())
}
#[cfg(feature = "desktop")]
pub fn configure(provider: String, action: String, secret: Option<String>) -> Result<(), String> {
    validate_provider(&provider)?;
    if action == "deactivate" {
        active()
            .lock()
            .map_err(|_| "Credential lock unavailable.")?
            .remove(&provider);
        return Ok(());
    }
    // Serialize vault operations; this function is called only on a blocking worker.
    let _vault = VAULT
        .lock()
        .map_err(|_| "Credential store lock unavailable.")?;
    let entry = keyring::Entry::new("org.sciforatlas.desktop.api", &provider)
        .map_err(|_| "OS credential store is unavailable.".to_string())?;
    match action.as_str() {
        "save" => {
            let secret = secret.ok_or("Enter an API key.")?;
            let value = header(&secret)?;
            entry.set_password(&secret).map_err(|_| {
                "Could not save key. Unlock the OS credential store and retry.".to_string()
            })?;
            active()
                .lock()
                .map_err(|_| "Credential lock unavailable.")?
                .insert(provider, value);
        }
        "activate" => {
            let secret = entry.get_password().map_err(|_| {
                "No accessible saved key. Unlock the OS credential store or save a key.".to_string()
            })?;
            active()
                .lock()
                .map_err(|_| "Credential lock unavailable.")?
                .insert(provider, header(&secret)?);
        }
        "remove" => {
            match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => {}
                Err(_) => return Err("Could not remove key from the OS credential store.".into()),
            }
            active()
                .lock()
                .map_err(|_| "Credential lock unavailable.")?
                .remove(&provider);
        }
        _ => return Err("Invalid credential action.".into()),
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_secrets_and_never_attaches_to_other_hosts() {
        assert!(header("test\nsecret").is_err());
        assert!(header("").is_err());
        assert!(header("test-only-key").unwrap().is_sensitive());
        assert!(authorization("evil.example").unwrap().is_none());
        assert!(authorization("api.openalex.org.evil.example")
            .unwrap()
            .is_none());
        assert!(validate_provider("arbitrary-service").is_err());
    }
}
