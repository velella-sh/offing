//! Port of `src/runtime-identity.ts`.

use crate::port::required::CoreResult;
use velella_ebb::purl_alias_data::CANONICAL_ALIASES;

/// Maps canonical package identities to the generic identities older runtime rules use.
pub fn detector_identity(purl: &str) -> CoreResult<String> {
    if let Some((_, legacy)) = CANONICAL_ALIASES
        .iter()
        .find(|(canonical, _)| *canonical == purl)
    {
        return Ok((*legacy).to_owned());
    }
    Ok(purl.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_canonical_runtime_identities() {
        assert_eq!(
            detector_identity("pkg:github/nodejs/node").unwrap(),
            "pkg:generic/nodejs"
        );
        assert_eq!(
            detector_identity("pkg:generic/nodejs").unwrap(),
            "pkg:generic/nodejs"
        );
        assert_eq!(
            detector_identity("pkg:npm/express").unwrap(),
            "pkg:npm/express"
        );
    }
}
