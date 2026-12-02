use std::net::Ipv6Addr;

use super::repo_url::{is_safe_authority, is_safe_segment, RepoUrl};

const EXAMPLE: &str = "Use the SSH address of the repository, like git@example.com:owner/repository.git";
const BAD_HOST: &str = "The repository address has an unsupported host name";

fn split_host_and_port(authority: &str) -> Option<(&str, Option<&str>)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let (host, after) = rest.split_once(']')?;
        host.parse::<Ipv6Addr>().ok()?;
        return match after {
            "" => Some((host, None)),
            _ => Some((host, Some(after.strip_prefix(':')?))),
        };
    }
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    let is_plain = host.starts_with(|character: char| character.is_ascii_alphanumeric()) && !host.contains(['[', ']']);
    is_plain.then_some((host, port))
}

fn is_valid_port(port: &str) -> bool {
    port.chars().all(|character| character.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|port| port > 0)
}

fn is_safe_user(user: &str) -> bool {
    !user.is_empty()
        && !user.starts_with('-')
        && user.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'))
}

impl RepoUrl {
    pub(super) fn parse_ssh(input: &str) -> Result<Self, String> {
        let web_style = input.strip_prefix("ssh://");
        let (login, typed_path) = match web_style {
            Some(rest) => rest.split_once('/'),
            None => input.split_once(':'),
        }
        .ok_or(EXAMPLE)?;
        let (user, authority) = login.split_once('@').unwrap_or(("git", login));
        if !is_safe_user(user) {
            return Err("The SSH address has an unsupported user name".to_string());
        }

        let (_, port) = Some(authority)
            .filter(|authority| is_safe_authority(authority))
            .and_then(split_host_and_port)
            .ok_or(BAD_HOST)?;
        if port.is_some_and(|port| !is_valid_port(port)) {
            return Err("The repository address has an unsupported port".to_string());
        }

        let path = typed_path.strip_suffix(".git").unwrap_or(typed_path);
        let relative_path = if web_style.is_some() { path } else { path.strip_prefix('/').unwrap_or(path) };
        if !relative_path.split('/').all(is_safe_segment) {
            return Err(EXAMPLE.to_string());
        }

        let authority = authority.to_ascii_lowercase();
        let text = match web_style {
            Some(_) => format!("ssh://{user}@{authority}/{typed_path}"),
            None => format!("{user}@{authority}:{typed_path}"),
        };
        Ok(Self { scheme: "ssh".to_string(), authority, path: path.to_string(), text })
    }

    pub fn ssh_host_and_port(&self) -> (&str, Option<&str>) {
        split_host_and_port(&self.authority).unwrap_or((self.authority.as_str(), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ssh_addresses() {
        let short = RepoUrl::parse_any("git@GitHub.com:owner/repo.git").unwrap();
        assert!(short.is_ssh());
        assert_eq!((short.text.as_str(), short.path.as_str()), ("git@github.com:owner/repo.git", "owner/repo"));
        assert_eq!(short.ssh_host_and_port(), ("github.com", None));

        let full = RepoUrl::parse_any("ssh://deploy@git.example.com:2222/srv/paper").unwrap();
        assert_eq!(full.text, "ssh://deploy@git.example.com:2222/srv/paper");
        assert_eq!(full.ssh_host_and_port(), ("git.example.com", Some("2222")));

        assert_eq!(RepoUrl::parse_any("ssh://git@[::1]:2222/repo").unwrap().ssh_host_and_port(), ("::1", Some("2222")));
        assert_eq!(RepoUrl::parse_any("example.com:/srv/repo.git").unwrap().text, "git@example.com:/srv/repo.git");
    }

    #[test]
    fn refuses_addresses_that_look_like_options() {
        for input in [
            "ssh://-oProxyCommand=x/a/b",
            "-x@host:repo",
            "git@-host:repo",
            "git@host:repo;id",
            "git@host:my repo",
            "git@host:../repo",
            "ssh://git@host:99999/repo",
            "git@host:",
            "ssh://git@[-x]/repo",
            "ssh://git@fe80::1/repo",
        ] {
            assert!(RepoUrl::parse_any(input).is_err(), "{input}");
        }
    }
}
