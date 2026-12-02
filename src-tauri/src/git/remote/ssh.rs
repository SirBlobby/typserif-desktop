use std::path::Path;

use base64::engine::general_purpose::{STANDARD as BASE64, STANDARD_NO_PAD};
use base64::Engine as _;
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::SshAccess;
use crate::git::programs::program;
use crate::git::repo_url::RepoUrl;

const HOST_KEY_TYPES: [&str; 5] = ["ssh-ed25519", "ecdsa-sha2-nistp256", "ecdsa-sha2-nistp384", "ecdsa-sha2-nistp521", "ssh-rsa"];
const HOST_ALIAS: &str = "typserif-git-server";
const DEFAULT_PORT: &str = "22";

#[derive(Serialize)]
pub struct ScannedHostKey {
    pub host_key: String,
    pub fingerprint: String,
}

pub fn is_host_key(line: &str) -> bool {
    line.split_once(' ').is_some_and(|(kind, data)| HOST_KEY_TYPES.contains(&kind) && BASE64.decode(data).is_ok_and(|key| !key.is_empty()))
}

pub fn fingerprint(public_key: &str) -> Option<String> {
    let mut fields = public_key.split_whitespace();
    let (kind, data) = (fields.next()?, fields.next()?);
    let label = if kind.starts_with("ecdsa-") { "ECDSA".to_string() } else { kind.trim_start_matches("ssh-").to_ascii_uppercase() };
    let digest = Sha256::digest(BASE64.decode(data).ok()?);
    Some(format!("{label} SHA256:{}", STANDARD_NO_PAD.encode(digest)))
}

fn pick_host_key(scan_output: &str) -> Option<String> {
    let keys: Vec<String> = scan_output
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(' ').map(|(_, key)| key.trim().to_string()))
        .filter(|key| is_host_key(key))
        .collect();
    HOST_KEY_TYPES.iter().find_map(|kind| keys.iter().find(|key| key.split(' ').next() == Some(*kind))).cloned()
}

fn config_value(config: &str, name: &str) -> Option<String> {
    config.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(' ')).map(str::to_string)
}

fn real_address(url: &RepoUrl, use_app_key: bool) -> Result<(String, String), String> {
    let (host, port) = url.ssh_host_and_port();
    let typed = (host.to_string(), port.unwrap_or(DEFAULT_PORT).to_string());
    if use_app_key {
        return Ok(typed);
    }
    let mut command = program("ssh");
    command.arg("-G");
    if let Some(port) = port {
        command.args(["-p", port]);
    }
    let output = command.arg(host).output().map_err(|error| start_error(&error))?;
    let config = String::from_utf8_lossy(&output.stdout);
    Ok((config_value(&config, "hostname").unwrap_or(typed.0), config_value(&config, "port").unwrap_or(typed.1)))
}

pub fn start_error(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => "SSH is not installed on this computer. Install OpenSSH and try again.".to_string(),
        _ => format!("Could not start SSH: {error}"),
    }
}

pub fn scan_host_key(url: &RepoUrl, use_app_key: bool) -> Result<ScannedHostKey, String> {
    if !url.is_ssh() {
        return Err("Only SSH addresses have a server key".to_string());
    }
    let (host, port) = real_address(url, use_app_key)?;
    let output = program("ssh-keyscan")
        .args(["-T", "10", "-t", "ed25519,ecdsa,rsa", "-p", port.as_str(), host.as_str()])
        .output()
        .map_err(|error| start_error(&error))?;
    let host_key = pick_host_key(&String::from_utf8_lossy(&output.stdout))
        .ok_or_else(|| format!("Could not read the SSH key of {host}. Check the address and your connection."))?;
    let fingerprint = fingerprint(&host_key).ok_or("The server sent an unreadable SSH key")?;
    Ok(ScannedHostKey { host_key, fingerprint })
}

pub fn write_known_hosts(path: &Path, access: &SshAccess) -> Result<(), String> {
    std::fs::write(path, format!("{HOST_ALIAS} {}\n", access.host_key)).map_err(|error| format!("Could not save the server key: {error}"))
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

fn ssh_path(path: &Path) -> String {
    let text = path.to_string_lossy().replace('%', "%%");
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}

pub fn ssh_command(known_hosts: &Path, app_key: Option<&Path>) -> String {
    let mut options = vec![
        format!("UserKnownHostsFile=\"{}\"", ssh_path(known_hosts)),
        "GlobalKnownHostsFile=/dev/null".to_string(),
        format!("HostKeyAlias={HOST_ALIAS}"),
    ];
    options.extend(
        [
            "StrictHostKeyChecking=yes",
            "VerifyHostKeyDNS=no",
            "UpdateHostKeys=no",
            "BatchMode=yes",
            "ControlMaster=no",
            "ControlPath=none",
            "ForwardAgent=no",
            "ClearAllForwardings=yes",
            "ConnectTimeout=15",
            "ServerAliveInterval=15",
            "ServerAliveCountMax=4",
        ]
        .map(str::to_string),
    );
    let mut command = "ssh".to_string();
    if let Some(key) = app_key {
        command.push_str(&format!(" -F none -i {}", shell_quote(&ssh_path(key))));
        options.extend(["IdentitiesOnly=yes", "IdentityAgent=none"].map(str::to_string));
    }
    for option in options {
        command.push_str(" -o ");
        command.push_str(&shell_quote(&option));
    }
    command
}

pub fn failure(mentions: impl Fn(&[&str]) -> bool, access: Option<&SshAccess>) -> Option<String> {
    let message = if mentions(&["ssh: not found", "ssh: command not found", "cannot run ssh"]) {
        "SSH is not installed on this computer. Install OpenSSH and try again."
    } else if mentions(&["host key verification failed", "remote host identification has changed"]) {
        "The Git server's key is not the one you trusted. If you expected a new key, check the server again in the link settings."
    } else if mentions(&["permission denied ("]) {
        if access.is_some_and(|access| access.app_key.is_some()) {
            "The Git server did not accept the Typserif Desktop key. Copy it from Settings, Git and add it to your account on the Git server."
        } else {
            "The Git server did not accept the SSH keys of this computer. A key with a passphrase has to be in your SSH agent. You can also use the Typserif Desktop key instead."
        }
    } else if mentions(&["connection refused", "connection timed out", "operation timed out", "no route to host", "network is unreachable"]) {
        "Could not reach the Git server over SSH"
    } else {
        return None;
    };
    Some(message.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GITHUB_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl";

    #[test]
    fn fingerprints_match_the_ones_servers_publish() {
        assert_eq!(fingerprint(GITHUB_KEY).as_deref(), Some("ED25519 SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU"));
        assert!(is_host_key(GITHUB_KEY));
        assert!(!is_host_key("ssh-ed25519 AAAA\nother ssh-rsa AAAA"));
    }

    #[test]
    fn the_strongest_host_key_is_picked() {
        let output = format!("# host:22 SSH-2.0\nhost ssh-rsa AAAA\nhost {GITHUB_KEY}\n");
        assert_eq!(pick_host_key(&output).as_deref(), Some(GITHUB_KEY));
        assert_eq!(pick_host_key("# nothing\n"), None);
    }

    #[test]
    fn the_server_key_is_always_checked() {
        let computer = ssh_command(Path::new("/cache/a b.hosts"), None);
        assert!(computer.contains("'StrictHostKeyChecking=yes'") && computer.contains("'UserKnownHostsFile=\"/cache/a b.hosts\"'"));
        assert!(!computer.contains("-F none") && !computer.contains("IdentityAgent"));
        let app = ssh_command(Path::new("/cache/a.hosts"), Some(Path::new("/data/it's/key")));
        assert!(app.contains(r"-F none -i '/data/it'\''s/key'") && app.contains("'IdentitiesOnly=yes'"));
    }
}
