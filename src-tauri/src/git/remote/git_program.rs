use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

use super::{ssh, RemoteRepo};
use crate::git::programs::program;

const IGNORED_LINES: [&str; 3] = ["cloning into", "warning:", "hint:"];

fn null_device() -> &'static str {
    if cfg!(windows) {
        "NUL"
    } else {
        "/dev/null"
    }
}

fn config_entries(repo: &RemoteRepo) -> Vec<(&'static str, String)> {
    let mut entries = vec![
        ("protocol.allow", "never".to_string()),
        ("protocol.https.allow", "always".to_string()),
        ("protocol.http.allow", "always".to_string()),
        ("protocol.ssh.allow", "always".to_string()),
        ("credential.helper", String::new()),
        ("clone.defaultRemoteName", "origin".to_string()),
        ("core.hooksPath", null_device().to_string()),
        ("http.followRedirects", "false".to_string()),
        ("http.lowSpeedLimit", "1000".to_string()),
        ("http.lowSpeedTime", "60".to_string()),
    ];
    if let (false, Some(token)) = (repo.url.is_ssh(), &repo.token) {
        let username = repo.username.as_deref().unwrap_or("git");
        let credentials = BASE64.encode(format!("{username}:{token}"));
        entries.push(("http.extraHeader", format!("Authorization: Basic {credentials}")));
    }
    entries
}

fn base_command(repo: &RemoteRepo, git_dir: Option<&Path>) -> Command {
    let mut command = program("git");
    if let Some(git_dir) = git_dir {
        command.arg("--git-dir").arg(git_dir);
    }
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_SSH", "GIT_SSH_COMMAND", "GIT_CONFIG_PARAMETERS"] {
        command.env_remove(name);
    }
    let entries = config_entries(repo);
    command
        .env("GIT_SSH_VARIANT", "ssh")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("GIT_LITERAL_PATHSPECS", "1")
        .env("GIT_CONFIG_COUNT", entries.len().to_string());
    for (index, (key, value)) in entries.into_iter().enumerate() {
        command.env(format!("GIT_CONFIG_KEY_{index}"), key).env(format!("GIT_CONFIG_VALUE_{index}"), value);
    }
    command
}

pub fn local_git(repo: &RemoteRepo, git_dir: &Path) -> Command {
    let mut command = base_command(repo, Some(git_dir));
    command.env("GIT_NO_LAZY_FETCH", "1");
    command
}

pub fn network_git(repo: &RemoteRepo, git_dir: Option<&Path>) -> Result<Command, String> {
    let mut command = base_command(repo, git_dir);
    if repo.url.is_ssh() {
        let access = repo.ssh.as_ref().ok_or("Check the Git server's key before using this repository")?;
        let known_hosts = repo.cache_dir.with_extension("hosts");
        ssh::write_known_hosts(&known_hosts, access)?;
        command.env("GIT_SSH_COMMAND", ssh::ssh_command(&known_hosts, access.app_key.as_deref()));
    }
    Ok(command)
}

fn first_useful_line(text: &str) -> &str {
    text.lines()
        .map(|line| line.trim().trim_start_matches("remote:").trim())
        .find(|line| !line.is_empty() && !IGNORED_LINES.iter().any(|ignored| line.to_lowercase().starts_with(ignored)))
        .unwrap_or("unknown error")
}

pub fn failure(stderr: &[u8], repo: &RemoteRepo) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lower = text.to_lowercase();
    let mentions = |needles: &[&str]| needles.iter().any(|needle| lower.contains(needle));
    let is_ssh = repo.url.is_ssh();
    if let Some(message) = is_ssh.then(|| ssh::failure(mentions, repo.ssh.as_ref())).flatten() {
        return message;
    }
    if mentions(&["authentication failed", "could not read username", "could not read password", "error: 403", "error: 401", "access denied"]) {
        return "The Git server did not accept the user name and access token. The token needs read and write access to this repository.".to_string();
    }
    if mentions(&["error: 301", "error: 302", "error: 307", "error: 308"]) {
        return "The Git server redirected the request. Use the exact clone address of the repository, often ending in .git.".to_string();
    }
    if mentions(&["non-fast-forward", "fetch first", "[rejected]"]) {
        return "The repository has new commits. Pull them first.".to_string();
    }
    if mentions(&["could not resolve host"]) {
        return "Could not find the Git server. Check the address and your connection.".to_string();
    }
    if mentions(&["couldn't find remote ref", "not found", "does not appear to be a git repository"]) {
        let hint = if is_ssh { "The SSH key needs access to it." } else { "Private repositories need an access token." };
        return format!("The Git server could not find the repository or branch. {hint}");
    }
    format!("Git failed: {}", first_useful_line(&text))
}

pub fn start_error(error: std::io::Error) -> String {
    match error.kind() {
        ErrorKind::NotFound => {
            "Git is not installed on this computer. Install it from git-scm.com to use this server. GitHub and GitLab work without it over https.".to_string()
        }
        _ => format!("Could not start Git: {error}"),
    }
}

fn finish(repo: &RemoteRepo, output: Output) -> Result<String, String> {
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(failure(&output.stderr, repo))
    }
}

pub fn run(repo: &RemoteRepo, mut command: Command) -> Result<String, String> {
    finish(repo, command.output().map_err(start_error)?)
}

pub fn run_with_input(repo: &RemoteRepo, mut command: Command, input: &[u8]) -> Result<String, String> {
    let mut child = command.stdin(Stdio::piped()).spawn().map_err(start_error)?;
    let written = child.stdin.take().map_or(Ok(()), |mut stdin| stdin.write_all(input));
    let result = finish(repo, child.wait_with_output().map_err(start_error)?)?;
    written.map_err(|error| format!("Git stopped unexpectedly: {error}"))?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::super::{Provider, SshAccess};
    use super::*;
    use crate::git::repo_url::RepoUrl;

    fn repo(address: &str) -> RemoteRepo {
        let url = RepoUrl::parse_any(address).unwrap();
        RemoteRepo {
            provider: if url.is_ssh() { Provider::Ssh } else { Provider::Generic },
            url,
            branch: "main".to_string(),
            folder: String::new(),
            username: None,
            token: Some("secret".to_string()),
            ssh: Some(SshAccess { host_key: "ssh-ed25519 AAAA".to_string(), app_key: None }),
            cache_dir: "cache".into(),
        }
    }

    #[test]
    fn tokens_are_only_sent_over_web_addresses() {
        let sends_token = |address: &str| config_entries(&repo(address)).iter().any(|(key, _)| *key == "http.extraHeader");
        assert!(sends_token("https://codeberg.org/a/b"));
        assert!(!sends_token("git@codeberg.org:a/b"));
    }

    #[test]
    fn explains_common_failures() {
        let ssh_repo = repo("git@example.com:a/b");
        assert!(failure(b"Host key verification failed.", &ssh_repo).contains("not the one you trusted"));
        assert!(failure(b"git@example.com: Permission denied (publickey).", &ssh_repo).contains("SSH agent"));
        let web_repo = repo("https://codeberg.org/a/b");
        assert!(failure(b"fatal: Authentication failed for 'https://codeberg.org/a/b'", &web_repo).contains("access token"));
        assert_eq!(failure(b"Cloning into bare repository 'x'...\nfatal: broken", &web_repo), "Git failed: fatal: broken");
    }
}
