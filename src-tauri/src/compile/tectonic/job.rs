use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::Files;

const SOURCE_FOLDER: &str = "source";
const OUTPUT_FOLDER: &str = "output";

static NEXT_JOB: AtomicU64 = AtomicU64::new(0);

pub struct Job {
    folder: PathBuf,
}

pub fn safe_relative_path(path: &str) -> Option<PathBuf> {
    if path.contains('\0') || path.contains('\\') || path.contains(':') {
        return None;
    }
    let mut cleaned = PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(part) => cleaned.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!cleaned.as_os_str().is_empty()).then_some(cleaned)
}

impl Job {
    pub fn create(jobs_folder: &Path, files: &Files) -> std::io::Result<Job> {
        let number = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
        let job = Job { folder: jobs_folder.join(format!("{}-{number}", std::process::id())) };
        let _ = fs::remove_dir_all(&job.folder);
        let source = job.source_folder();
        fs::create_dir_all(&source)?;
        fs::create_dir_all(job.output_folder())?;
        for (path, bytes) in files {
            let Some(relative) = safe_relative_path(path) else { continue };
            let destination = source.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(destination, bytes)?;
        }
        Ok(job)
    }

    pub fn source_folder(&self) -> PathBuf {
        self.folder.join(SOURCE_FOLDER)
    }

    pub fn output_folder(&self) -> PathBuf {
        self.folder.join(OUTPUT_FOLDER)
    }

    pub fn read_output(&self, name: &str, max_bytes: u64) -> std::io::Result<Vec<u8>> {
        let path = self.output_folder().join(name);
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_file() || metadata.len() > max_bytes {
            return Err(std::io::Error::from(std::io::ErrorKind::InvalidData));
        }
        let mut bytes = Vec::new();
        fs::File::open(path)?.take(max_bytes).read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[cfg(test)]
mod tests {
    use super::safe_relative_path;

    #[test]
    fn paths_outside_the_job_are_refused() {
        assert!(safe_relative_path("chapters/one.tex").is_some());
        for path in ["", "../main.tex", "/etc/passwd", "C:/main.tex", "a\\..\\b.tex"] {
            assert!(safe_relative_path(path).is_none(), "{path}");
        }
    }
}
