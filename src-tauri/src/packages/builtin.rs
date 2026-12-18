use typst::syntax::package::PackageSpec;

const NAMESPACE: &str = "typserif";
const UTILS_NAME: &str = "utils";
const UTILS_VERSION: &str = "0.1.0";
const UTILS_FILES: [(&str, &str); 2] = [("typst.toml", include_str!("builtin/utils/typst.toml")), ("lib.typ", include_str!("builtin/utils/lib.typ"))];

pub fn is_builtin(spec: &PackageSpec) -> bool {
    spec.namespace.as_str() == NAMESPACE && spec.name.as_str() == UTILS_NAME && spec.version.to_string() == UTILS_VERSION
}

pub fn file(spec: &PackageSpec, path: &str) -> Option<&'static [u8]> {
    if !is_builtin(spec) {
        return None;
    }
    UTILS_FILES.iter().find(|(name, _)| *name == path).map(|(_, text)| text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_only_the_known_version() {
        let utils: PackageSpec = "@typserif/utils:0.1.0".parse().unwrap();
        assert!(file(&utils, "lib.typ").is_some());
        assert!(file(&utils, "other.typ").is_none());
        assert!(!is_builtin(&"@typserif/utils:9.9.9".parse().unwrap()));
        assert!(!is_builtin(&"@oskar/utils:0.1.0".parse().unwrap()));
    }
}
