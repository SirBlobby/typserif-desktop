const MAX_BRANCH_LENGTH: usize = 200;
const MAX_EXCLUDED_PATHS: usize = 100;
const MAX_EXCLUDED_PATH_LENGTH: usize = 512;
const FORBIDDEN_BRANCH_CHARACTERS: &[char] = &[' ', '~', '^', ':', '?', '*', '[', '\\'];

#[derive(Clone, Default)]
pub struct RepoUrl {
    pub scheme: String,
    pub authority: String,
    pub path: String,
    pub text: String,
}

pub(super) fn is_safe_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.' | '~'))
}

pub(super) fn is_safe_authority(authority: &str) -> bool {
    !authority.is_empty()
        && !authority.starts_with(':')
        && authority.chars().all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '.' | ':' | '[' | ']'))
}

fn split_scheme(text: &str) -> Option<(&'static str, &str)> {
    ["https", "http"]
        .into_iter()
        .find_map(|scheme| Some((scheme, text.strip_prefix(scheme)?.strip_prefix("://")?)))
}

impl RepoUrl {
    pub fn parse_any(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        if trimmed.starts_with("ssh://") || (!trimmed.contains("://") && trimmed.contains(':')) {
            Self::parse_ssh(trimmed)
        } else {
            Self::parse(trimmed)
        }
    }

    fn parse(input: &str) -> Result<Self, String> {
        let trimmed = input.trim().trim_end_matches('/');
        let (scheme, rest) =
            split_scheme(trimmed).ok_or("Use the https:// or SSH address of the repository, like https://github.com/owner/repository")?;

        let (authority, full_path) = rest.split_once('/').ok_or("The address needs the path of the repository")?;
        if authority.contains('@') {
            return Err("Put the user name and access token in their own fields instead of the address".to_string());
        }
        if !is_safe_authority(authority) {
            return Err("The repository address has an unsupported host name".to_string());
        }

        let path = full_path.strip_suffix(".git").unwrap_or(full_path);
        if !path.split('/').all(is_safe_segment) {
            return Err("The address needs the owner and repository name, like https://github.com/owner/repository".to_string());
        }

        let authority = authority.to_ascii_lowercase();
        Ok(Self {
            scheme: scheme.to_string(),
            text: format!("{scheme}://{authority}/{full_path}"),
            authority,
            path: path.to_string(),
        })
    }

    pub fn parse_server(input: &str) -> Result<Self, String> {
        let trimmed = input.trim().trim_end_matches('/');
        let (scheme, authority) = split_scheme(trimmed).unwrap_or(("https", trimmed));
        if !is_safe_authority(authority) {
            return Err("Enter only the server address, like gitlab.example.com".to_string());
        }
        let authority = authority.to_ascii_lowercase();
        Ok(Self {
            scheme: scheme.to_string(),
            text: format!("{scheme}://{authority}"),
            authority,
            path: String::new(),
        })
    }

    pub fn is_ssh(&self) -> bool {
        self.scheme == "ssh"
    }

    pub fn web_base(&self) -> String {
        format!("{}://{}", self.scheme, self.authority)
    }

    pub fn is_same_server(&self, other: &Self) -> bool {
        self.scheme == other.scheme && self.authority.trim_start_matches("www.") == other.authority.trim_start_matches("www.")
    }
}

pub fn is_clean_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && path.split('/').all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

pub fn clean_branch(branch: &str) -> Result<String, String> {
    let branch = branch.trim();
    let is_valid = !branch.is_empty()
        && branch.len() <= MAX_BRANCH_LENGTH
        && !branch.starts_with(['-', '/', '.'])
        && !branch.ends_with(['/', '.'])
        && !branch.ends_with(".lock")
        && !branch.contains("..")
        && !branch.contains("//")
        && !branch.contains("@{")
        && !branch.chars().any(|character| character.is_control() || FORBIDDEN_BRANCH_CHARACTERS.contains(&character));
    if is_valid {
        Ok(branch.to_string())
    } else {
        Err("That is not a valid branch name".to_string())
    }
}

pub fn clean_folder(folder: &str) -> Result<String, String> {
    let folder = folder.trim().trim_matches('/');
    if folder.is_empty() {
        return Ok(String::new());
    }
    if is_clean_path(folder) {
        Ok(folder.to_string())
    } else {
        Err("That is not a valid folder in the repository".to_string())
    }
}

pub fn clean_excluded_paths(paths: &[String]) -> Result<Vec<String>, String> {
    let cleaned: Vec<String> = paths
        .iter()
        .map(|path| path.trim().trim_start_matches("./").trim_start_matches('/').to_string())
        .filter(|path| !path.is_empty())
        .collect();
    if cleaned.len() > MAX_EXCLUDED_PATHS {
        return Err("Too many excluded paths".to_string());
    }
    if cleaned.iter().any(|path| path.len() > MAX_EXCLUDED_PATH_LENGTH || path.chars().any(char::is_control)) {
        return Err("Excluded paths must be short and on one line each".to_string());
    }
    Ok(cleaned)
}

pub fn clean_token(token: Option<&str>) -> Option<String> {
    token.map(str::trim).filter(|token| !token.is_empty()).map(str::to_string)
}

pub fn clean_username(username: Option<&str>) -> Option<String> {
    username
        .map(|username| username.trim().chars().filter(|character| !character.is_control() && *character != ':').collect::<String>())
        .filter(|username| !username.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_web_addresses() {
        let url = RepoUrl::parse_any("https://GitLab.example.com:8443/group/sub/repo.git/").unwrap();
        assert_eq!((url.authority.as_str(), url.path.as_str()), ("gitlab.example.com:8443", "group/sub/repo"));
        assert_eq!(url.text, "https://gitlab.example.com:8443/group/sub/repo.git");
        for input in ["https://user:token@github.com/a/b", "https://github.com/a/../b", "https://github.com/a/b?x=1", "file:///etc/a"] {
            assert!(RepoUrl::parse_any(input).is_err(), "{input}");
        }
    }

    #[test]
    fn accounts_only_match_their_own_server() {
        let server = RepoUrl::parse_server("github.com").unwrap();
        let matches = |text: &str| server.is_same_server(&RepoUrl::parse_any(text).unwrap());
        assert!(matches("https://www.github.com/a/b"));
        assert!(!matches("http://github.com/a/b"));
        assert!(!matches("https://github.com.example.com/a/b"));
        assert!(RepoUrl::parse_server("https://gitlab.com/group").is_err());
    }
}
