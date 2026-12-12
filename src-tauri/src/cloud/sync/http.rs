const REQUEST_TIMEOUT_SECS: u64 = 30;

pub(super) fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .middleware(crate::accounts::spaces::add_space_header)
        .build()
}

pub(super) fn endpoint(server_url: &str, path: &str) -> String {
    format!("{}/api/desktop{}", server_url.trim_end_matches('/'), path)
}

pub(super) fn describe(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            if body.is_empty() {
                format!("Server returned {}", code)
            } else {
                body
            }
        }
        other => other.to_string(),
    }
}
