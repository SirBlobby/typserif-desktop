use std::collections::HashMap;

use typst::foundations::Bytes;

#[derive(Default)]
pub struct ReusedFiles {
    files: HashMap<String, Bytes>,
}

impl ReusedFiles {
    pub fn refresh(&mut self, current: HashMap<String, Vec<u8>>) -> HashMap<String, Bytes> {
        let mut previous = std::mem::take(&mut self.files);
        self.files = current
            .into_iter()
            .map(|(name, data)| {
                let reused = previous.remove(&name).filter(|known| known[..] == data[..]);
                (name, reused.unwrap_or_else(|| Bytes::new(data)))
            })
            .collect();
        self.files.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(entries: &[(&str, &str)]) -> HashMap<String, Vec<u8>> {
        entries.iter().map(|(name, text)| (name.to_string(), text.as_bytes().to_vec())).collect()
    }

    #[test]
    fn changed_and_removed_files_are_not_kept() {
        let mut reused = ReusedFiles::default();
        reused.refresh(files(&[("main.typ", "one"), ("old.typ", "old")]));
        let current = reused.refresh(files(&[("main.typ", "two")]));
        assert_eq!(current.len(), 1);
        assert_eq!(&current["main.typ"][..], b"two");
    }
}
