//! Port of `src/kube-release.ts`.

use crate::port::offing_error::js_trim;
use regex::Regex;
use std::sync::OnceLock;

pub type Release = (u32, u32);

fn version_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"^v?([0-9]{1,3})\.([0-9]{1,3})(?:\.([0-9]{1,6}))?(?:[-+][0-9A-Za-z.+-]*)?$")
            .unwrap()
    })
}

pub fn parse_kube_version(value: &str) -> Option<Release> {
    let captures = version_pattern().captures(js_trim(value))?;
    let major = captures.get(1)?.as_str().parse().ok()?;
    let minor = captures.get(2)?.as_str().parse().ok()?;
    Some((major, minor))
}
