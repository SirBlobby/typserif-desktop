use std::io::Read;
use std::path::Path;
use std::process::Command;

use super::git_program::{failure, local_git, network_git, run, run_with_input, start_error};
use super::{ChangeKind, FileChange, RemoteEntry, RemoteRepo};
use crate::git::file_rules::MAX_FILE_BYTES;

const INDEX_FILE_NAME: &str = "typserif-index";
const FILE_MODE: &str = "100644";
const SYMLINK_MODE: &str = "120000";
const PREFETCH_BATCH: usize = 500;
const DEFAULT_AUTHOR_NAME: &str = "Typserif Desktop";
const DEFAULT_AUTHOR_EMAIL: &str = "typserif-desktop@localhost";

fn branch_ref(repo: &RemoteRepo) -> String {
    format!("refs/heads/{}", repo.branch)
}

fn is_cached(repo: &RemoteRepo) -> bool {
    repo.cache_dir.join("HEAD").exists()
}

fn clone(repo: &RemoteRepo) -> Result<(), String> {
    let partial = repo.cache_dir.with_extension("partial");
    let _ = std::fs::remove_dir_all(&partial);
    let _ = std::fs::remove_dir_all(&repo.cache_dir);
    if let Some(root) = repo.cache_dir.parent() {
        std::fs::create_dir_all(root).map_err(|error| format!("Could not create the Git cache: {error}"))?;
    }
    let mut command = network_git(repo, None)?;
    command
        .args(["clone", "--bare", "--depth=1", "--filter=blob:none", "--single-branch", "--no-tags"])
        .args(["--branch", repo.branch.as_str(), "--", repo.url.text.as_str()])
        .arg(&partial);
    if let Err(error) = run(repo, command) {
        let _ = std::fs::remove_dir_all(&partial);
        return Err(error);
    }
    std::fs::rename(&partial, &repo.cache_dir).map_err(|error| format!("Could not save the Git cache: {error}"))
}

fn fetch(repo: &RemoteRepo) -> Result<(), String> {
    if !is_cached(repo) {
        return clone(repo);
    }
    let mut command = network_git(repo, Some(&repo.cache_dir))?;
    command
        .args(["fetch", "--depth=1", "--filter=blob:none", "--no-tags", "--update-head-ok", "origin"])
        .arg(format!("+{0}:{0}", branch_ref(repo)));
    run(repo, command).map(|_| ())
}

fn has_commit(repo: &RemoteRepo, commit: &str) -> bool {
    let mut command = local_git(repo, &repo.cache_dir);
    command.args(["cat-file", "-e", format!("{commit}^{{commit}}").as_str()]);
    is_cached(repo) && run(repo, command).is_ok()
}

fn require_commit(repo: &RemoteRepo, commit: &str) -> Result<(), String> {
    if has_commit(repo, commit) {
        return Ok(());
    }
    fetch(repo)?;
    if has_commit(repo, commit) {
        Ok(())
    } else {
        Err("The repository has changed since the last sync. Pull the latest changes first.".to_string())
    }
}

pub fn head(repo: &RemoteRepo) -> Result<String, String> {
    fetch(repo)?;
    let mut command = local_git(repo, &repo.cache_dir);
    command.args(["rev-parse", "--verify", format!("{}^{{commit}}", branch_ref(repo)).as_str()]);
    run(repo, command)
}

fn listed_entry(repo: &RemoteRepo, line: &str) -> Option<RemoteEntry> {
    let (header, full_path) = line.split_once('\t')?;
    let mut fields = header.split(' ');
    let (mode, kind, sha) = (fields.next()?, fields.next()?, fields.next()?);
    (kind == "blob" && mode != SYMLINK_MODE).then_some(())?;
    Some(RemoteEntry { path: repo.relative_path(full_path)?, sha: sha.to_string(), size: None })
}

pub fn list_files(repo: &RemoteRepo, commit: &str) -> Result<Vec<RemoteEntry>, String> {
    require_commit(repo, commit)?;
    let mut command = local_git(repo, &repo.cache_dir);
    command.args(["ls-tree", "-r", "-z", commit]);
    if !repo.folder.is_empty() {
        command.args(["--", format!("{}/", repo.folder).as_str()]);
    }
    let output = run(repo, command)?;
    Ok(output.split('\0').filter_map(|line| listed_entry(repo, line)).collect())
}

pub fn prefetch(repo: &RemoteRepo, entries: &[RemoteEntry]) -> Result<(), String> {
    for batch in entries.chunks(PREFETCH_BATCH) {
        let mut command = network_git(repo, Some(&repo.cache_dir))?;
        command
            .args(["-c", "fetch.negotiationAlgorithm=noop", "fetch", "origin", "--no-tags", "--no-write-fetch-head"])
            .args(["--recurse-submodules=no", "--filter=blob:none", "--stdin"]);
        let shas: Vec<&str> = batch.iter().map(|entry| entry.sha.as_str()).collect();
        run_with_input(repo, command, shas.join("\n").as_bytes())?;
    }
    Ok(())
}

pub fn read_blob(repo: &RemoteRepo, sha: &str) -> Result<Option<Vec<u8>>, String> {
    let mut command = network_git(repo, Some(&repo.cache_dir))?;
    let mut child = command.args(["cat-file", "blob", sha]).spawn().map_err(start_error)?;
    let mut bytes = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        stdout.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    }
    if bytes.len() as u64 > MAX_FILE_BYTES {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(None);
    }
    let output = child.wait_with_output().map_err(start_error)?;
    if output.status.success() {
        Ok(Some(bytes))
    } else {
        Err(failure(&output.stderr, repo))
    }
}

fn index_entry(repo: &RemoteRepo, base_commit: &str, change: &FileChange) -> Result<String, String> {
    let path = repo.full_path(&change.path);
    if change.kind == ChangeKind::Deleted {
        return Ok(format!("0 {}\t{path}\0", "0".repeat(base_commit.len())));
    }
    let mut command = local_git(repo, &repo.cache_dir);
    command.args(["hash-object", "-w", "--stdin"]);
    let sha = run_with_input(repo, command, &change.content)?;
    Ok(format!("{FILE_MODE} {sha}\t{path}\0"))
}

fn index_git(repo: &RemoteRepo, index: &Path) -> Command {
    let mut command = local_git(repo, &repo.cache_dir);
    command.env("GIT_INDEX_FILE", index);
    command
}

fn write_tree(repo: &RemoteRepo, index: &Path, base_commit: &str, changes: &[FileChange]) -> Result<String, String> {
    let mut read_tree = index_git(repo, index);
    read_tree.args(["read-tree", base_commit]);
    run(repo, read_tree)?;

    let entries = changes.iter().map(|change| index_entry(repo, base_commit, change)).collect::<Result<Vec<String>, String>>()?;
    let mut update_index = index_git(repo, index);
    update_index.args(["update-index", "-z", "--index-info"]);
    run_with_input(repo, update_index, entries.concat().as_bytes())?;

    let mut write_tree = index_git(repo, index);
    write_tree.args(["write-tree", "--missing-ok"]);
    run(repo, write_tree)
}

fn git_setting(repo: &RemoteRepo, name: &str) -> Option<String> {
    let mut command = local_git(repo, &repo.cache_dir);
    command.args(["config", "--get", name]);
    run(repo, command).ok().filter(|value| !value.is_empty())
}

fn commit_tree(repo: &RemoteRepo, tree: &str, base_commit: &str, message: &str) -> Result<String, String> {
    let name = git_setting(repo, "user.name").or_else(|| repo.username.clone()).unwrap_or_else(|| DEFAULT_AUTHOR_NAME.to_string());
    let email = git_setting(repo, "user.email").unwrap_or_else(|| DEFAULT_AUTHOR_EMAIL.to_string());
    let mut command = local_git(repo, &repo.cache_dir);
    command
        .env("GIT_AUTHOR_NAME", &name)
        .env("GIT_AUTHOR_EMAIL", &email)
        .env("GIT_COMMITTER_NAME", &name)
        .env("GIT_COMMITTER_EMAIL", &email)
        .args(["commit-tree", tree, "-p", base_commit, "-F", "-"]);
    run_with_input(repo, command, message.as_bytes())
}

pub fn commit(repo: &RemoteRepo, base_commit: &str, changes: &[FileChange], message: &str) -> Result<String, String> {
    require_commit(repo, base_commit)?;
    let index = repo.cache_dir.join(INDEX_FILE_NAME);
    let _ = std::fs::remove_file(&index);
    let tree = write_tree(repo, &index, base_commit, changes);
    let _ = std::fs::remove_file(&index);
    let commit = commit_tree(repo, &tree?, base_commit, message)?;

    let mut push = network_git(repo, Some(&repo.cache_dir))?;
    push.args(["push", "origin", format!("{commit}:{}", branch_ref(repo)).as_str()]);
    run(repo, push)?;

    let mut update_ref = local_git(repo, &repo.cache_dir);
    update_ref.args(["update-ref", branch_ref(repo).as_str(), commit.as_str()]);
    run(repo, update_ref)?;
    Ok(commit)
}
