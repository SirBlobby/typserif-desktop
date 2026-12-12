use std::io::{Read, Result};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use super::errors::parse_errors;
use super::job::{safe_relative_path, Job};
use super::{Engine, Files};
use crate::compile::diagnostics::Diagnostic;

const TIMEOUT: Duration = Duration::from_secs(90);
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_CAPTURED_OUTPUT: usize = 256 * 1024;
const KEPT_VARIABLES: &[&str] = &["PATH", "SSL_CERT_FILE", "SSL_CERT_DIR", "HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy", "NO_PROXY", "no_proxy"];

#[cfg(target_os = "linux")]
const MAX_MEMORY_BYTES: u64 = 2048 * 1024 * 1024;

fn failure(message: impl Into<String>) -> Vec<Diagnostic> {
    vec![Diagnostic::error(message.into())]
}

#[cfg(target_os = "linux")]
fn limit_resources(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    let limits = [
        (libc::RLIMIT_CORE, 0),
        (libc::RLIMIT_CPU, TIMEOUT.as_secs() + 5),
        (libc::RLIMIT_AS, MAX_MEMORY_BYTES),
        (libc::RLIMIT_FSIZE, MAX_FILE_BYTES),
    ];
    unsafe {
        command.pre_exec(move || {
            for (resource, value) in limits {
                let limit = libc::rlimit { rlim_cur: value as libc::rlim_t, rlim_max: value as libc::rlim_t };
                if libc::setrlimit(resource, &limit) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }
}

#[cfg(windows)]
fn limit_resources(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(any(target_os = "linux", windows)))]
fn limit_resources(_command: &mut Command) {}

fn build_command(engine: &Engine, job: &Job, entrypoint: &Path) -> Command {
    let mut command = Command::new(&engine.program);
    if cfg!(unix) {
        command.env_clear();
        for name in KEPT_VARIABLES {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        command.env("HOME", &engine.folder);
    }
    command
        .args(["-X", "compile"])
        .arg(entrypoint)
        .args(["--untrusted", "--keep-logs", "--outdir"])
        .arg(job.output_folder())
        .current_dir(job.source_folder())
        .env("TECTONIC_CACHE_DIR", engine.folder.join("cache"))
        .env("TECTONIC_UNTRUSTED_MODE", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    limit_resources(&mut command);
    command
}

fn capture(reader: Option<impl Read + Send + 'static>) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let Some(mut reader) = reader else { return kept };
        let mut chunk = [0u8; 8192];
        while let Ok(count) = reader.read(&mut chunk) {
            if count == 0 {
                break;
            }
            let room = MAX_CAPTURED_OUTPUT.saturating_sub(kept.len());
            kept.extend_from_slice(&chunk[..count.min(room)]);
        }
        kept
    })
}

fn finish_in_time(child: &mut Child) -> Result<Option<bool>> {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status.success()));
        }
        if Instant::now() >= deadline {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

pub fn compile(engine: &Engine, entrypoint: &str, files: &Files) -> std::result::Result<Vec<u8>, Vec<Diagnostic>> {
    let entry = safe_relative_path(entrypoint).ok_or_else(|| failure("The main LaTeX file has an invalid name"))?;
    let job = Job::create(&engine.folder.join("jobs"), files).map_err(|error| failure(format!("Could not prepare the LaTeX files: {error}")))?;
    let mut child = build_command(engine, &job, &entry)
        .spawn()
        .map_err(|error| failure(format!("The LaTeX engine could not start: {error}")))?;
    let output = capture(child.stdout.take());
    let problems = capture(child.stderr.take());
    let finished = finish_in_time(&mut child).map_err(|error| failure(format!("The LaTeX engine stopped: {error}")))?;
    let Some(succeeded) = finished else {
        return Err(failure(format!("LaTeX took longer than {} seconds and was stopped", TIMEOUT.as_secs())));
    };

    let mut log = output.join().unwrap_or_default();
    log.push(b'\n');
    log.extend(problems.join().unwrap_or_default());
    let pdf_name = entry.with_extension("pdf").file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let pdf = succeeded.then(|| job.read_output(&pdf_name, MAX_FILE_BYTES).ok()).flatten();
    match pdf {
        Some(bytes) if !bytes.is_empty() => Ok(bytes),
        _ => Err(parse_errors(&String::from_utf8_lossy(&log), entrypoint, files)),
    }
}
