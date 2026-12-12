use serde::{Deserialize, Serialize};

use super::http::{agent, describe, endpoint};

pub const MIN_SERVER_VERSION: &str = "2.0.0";

fn parse_version(version: &str) -> (u32, u32, u32) {
    let mut parts = version.trim().split('.').map(|part| part.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn version_at_least(actual: &str, required: &str) -> bool {
    parse_version(actual) >= parse_version(required)
}

#[derive(Deserialize)]
struct ServerVersionInfo {
    server_version: String,
    min_desktop_version: String,
    #[serde(default)]
    features: Vec<String>,
}

#[derive(Serialize, Clone)]
pub struct CompatibilityStatus {
    pub compatible: bool,
    pub server_version: String,
    pub desktop_version: String,
    pub min_server_version: String,
    pub min_desktop_version: String,
    pub message: Option<String>,
    pub features: Vec<String>,
}

pub fn check_compatibility(server_url: &str) -> CompatibilityStatus {
    let desktop_version = env!("CARGO_PKG_VERSION").to_string();

    let info = agent()
        .get(&endpoint(server_url, "/version"))
        .call()
        .map_err(describe)
        .and_then(|response| response.into_json::<ServerVersionInfo>().map_err(|e| e.to_string()));

    match info {
        Ok(info) => {
            let server_too_old = !version_at_least(&info.server_version, MIN_SERVER_VERSION);
            let desktop_too_old = !version_at_least(&desktop_version, &info.min_desktop_version);

            let message = if server_too_old {
                Some(format!(
                    "This app requires a Typserif server v{} or newer (server is running v{}). Ask the administrator to update it.",
                    MIN_SERVER_VERSION, info.server_version
                ))
            } else if desktop_too_old {
                Some(format!(
                    "This Typserif server requires Typserif Desktop v{} or newer (you have v{}). Please update the app.",
                    info.min_desktop_version, desktop_version
                ))
            } else {
                None
            };

            CompatibilityStatus {
                compatible: !server_too_old && !desktop_too_old,
                server_version: info.server_version,
                desktop_version,
                min_server_version: MIN_SERVER_VERSION.to_string(),
                min_desktop_version: info.min_desktop_version,
                message,
                features: info.features,
            }
        }
        Err(_) => CompatibilityStatus {
            compatible: false,
            server_version: "unknown".to_string(),
            desktop_version,
            min_server_version: MIN_SERVER_VERSION.to_string(),
            min_desktop_version: "unknown".to_string(),
            message: Some(format!(
                "Could not determine the server's version. It may be unreachable, or older than v{} which doesn't support version checks. Please update the server.",
                MIN_SERVER_VERSION
            )),
            features: Vec::new(),
        },
    }
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Account {
    pub user_id: String,
    pub username: String,
    pub email: String,
}

#[derive(Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: String,
    pub username: String,
    pub email: String,
}

pub fn sign_in_url(server_url: &str) -> String {
    format!("{}/desktop/link", server_url.trim_end_matches('/'))
}

pub fn login_with_code(
    server_url: &str,
    code: &str,
    device_name: &str,
) -> Result<LoginResponse, String> {
    let status = check_compatibility(server_url);
    if !status.compatible {
        return Err(status
            .message
            .unwrap_or_else(|| "This server is not compatible with this app.".to_string()));
    }

    agent()
        .post(&endpoint(server_url, "/auth/exchange"))
        .send_json(ureq::json!({
            "code": code,
            "device_name": device_name,
            "client_version": env!("CARGO_PKG_VERSION"),
        }))
        .map_err(describe)?
        .into_json::<LoginResponse>()
        .map_err(|e| e.to_string())
}

pub fn logout(server_url: &str, token: &str) -> Result<(), String> {
    agent()
        .post(&endpoint(server_url, "/auth/logout"))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?;
    Ok(())
}

pub fn me(server_url: &str, token: &str) -> Result<Account, String> {
    agent()
        .get(&endpoint(server_url, "/auth/me"))
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_json::<Account>()
        .map_err(|e| e.to_string())
}
