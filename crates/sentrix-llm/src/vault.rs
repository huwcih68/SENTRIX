use crate::Provider;
use anyhow::{Result, anyhow, ensure};
#[cfg(target_os = "linux")]
use keyring_core as keyring;
use secrecy::SecretString;

#[cfg(any(windows, target_os = "linux"))]
use sha2::{Digest, Sha256};

#[cfg(any(windows, target_os = "linux"))]
pub(super) fn account(provider: &Provider) -> Result<String> {
    provider.validate()?;
    let endpoint = provider.endpoint()?;
    let mut identifier = format!(
        "{}:{}",
        provider.kind,
        endpoint.as_str().trim_end_matches('/')
    );
    // Hash case-sensitive paths before they reach a case-insensitive vault.
    if provider.slot != 0 {
        identifier.push('\0');
        identifier.push_str(&provider.slot.to_string());
    }
    Ok(format!("{:x}", Sha256::digest(identifier.as_bytes())))
}

#[cfg(any(windows, target_os = "linux"))]
fn entry(provider: &Provider) -> Result<keyring::Entry> {
    let account = account(provider)?;
    #[cfg(windows)]
    let result = keyring::Entry::new("org.sentrix.provider", &account);
    #[cfg(target_os = "linux")]
    let result = {
        use dbus_secret_service_keyring_store::Store;
        use keyring::api::CredentialStoreApi;
        let config = std::collections::HashMap::from([("connect-timeout", "3")]);
        Store::new_with_configuration(&config)
            .and_then(|store| store.build("org.sentrix.provider", &account, None))
    };
    result.map_err(|_| anyhow!("OS credential service unavailable"))
}

pub(super) fn validate_key(key: &str) -> Result<()> {
    ensure!(
        !key.is_empty() && key.len() <= 1200 && key.bytes().all(|b| b.is_ascii_graphic()),
        "Invalid API key"
    );
    Ok(())
}

/// Blocking OS call. The caller owns and should wipe its original input.
pub fn save_key(provider: &Provider, key: &str) -> Result<()> {
    validate_key(key)?;
    #[cfg(any(windows, target_os = "linux"))]
    {
        entry(provider)?
            .set_password(key)
            .map_err(|_| anyhow!("Could not write the OS credential vault"))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = provider;
        Err(anyhow!("No OS credential backend"))
    }
}

/// Blocking and idempotent.
pub fn delete_key(provider: &Provider) -> Result<()> {
    #[cfg(any(windows, target_os = "linux"))]
    match entry(provider)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err(anyhow!("Could not delete OS credential")),
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = provider;
        Err(anyhow!("No OS credential backend"))
    }
}

fn read(provider: &Provider) -> Result<SecretString> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        entry(provider)?
            .get_password()
            .map(SecretString::from)
            .map_err(|_| anyhow!("API key missing or OS credential service unavailable"))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = provider;
        Err(anyhow!("No OS credential backend"))
    }
}

pub(crate) async fn load(provider: &Provider) -> Result<Option<SecretString>> {
    let settings = provider.clone();
    let result = tokio::task::spawn_blocking(move || read(&settings))
        .await
        .map_err(|_| anyhow!("Credential worker unavailable"))?;
    match result {
        Ok(key) => Ok(Some(key)),
        // Loopback servers commonly run without auth, including headless Linux
        // systems without a DBus session. No plaintext fallback exists.
        Err(_) if provider.is_local() => Ok(None),
        Err(error) => Err(error),
    }
}
