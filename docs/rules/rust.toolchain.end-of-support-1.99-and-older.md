---
title: "Rust 1.99 is no longer supported — dates, impact, migration"
description: "The Rust project only provides support and security updates for the most recent stable release, so a release line is unsupported once the next stable release ships."
layout: doc
permalink: "/rules/rust.toolchain.end-of-support-1.99-and-older.html"
canonical_url: "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.99-and-older.html"
image: "/assets/og/rust.toolchain.end-of-support-1.99-and-older.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/rust.toolchain.end-of-support-1.99-and-older.json"
---

# Rust 1.99 is no longer supported

**End of support** as of 2026-11-12. Replacement: The latest stable Rust release. Source: [Rust security policy](https://www.rust-lang.org/policies/security).

Check a version:

```bash
offing check pkg:github/rust-lang/rust
```

The Rust project only provides support and security updates for the most recent stable release, so a release line is unsupported once the next stable release ships. Rust 1.100 was released on 2026-11-12.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:github/rust-lang/rust` |
| Affected versions | `vers:semver/>=1.99.0\|<1.100.0` |
| Date from the source | 2026-11-12 |
| Replacement | The latest stable Rust release |
| Evidence last seen | 2026-11-24 |
| Reviewed | 2026-11-28 by codex-agent, drafted by the `rust-1` importer |
| Review due | 2027-01-12 (45 days after the last review) |
| Rule ID | `rust.toolchain.end-of-support-1.99-and-older` |

## Sources

- [Rust security policy](https://www.rust-lang.org/policies/security) (accessed 2026-11-28)
- [Rust release notes (release dates)](https://github.com/rust-lang/rust/blob/master/RELEASES.md) (accessed 2026-11-28)

## Migration

**Constraints**

- Keep the toolchain in rust-toolchain(.toml), CI (for example dtolnay/rust-toolchain or rustup), and container images on one supported release.
- Check the project's MSRV (`rust-version`) separately: raising the toolchain does not require raising it.

**Steps**

1. **Raise the pinned toolchain.** Change the reported channel in rust-toolchain(.toml) to the latest stable release, or to `stable`, so the project follows supported releases.
2. **Align other toolchain surfaces.** Update CI toolchain setup and Dockerfile `rust:` images so they match the new release.

**Verification**

- `rustc --version`: Confirm the active toolchain is the intended release.
- `cargo build --all-targets && cargo test`: Build and test every target on the new toolchain.
- `cargo clippy --all-targets`: Review the lints the newer toolchain reports.

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)
- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)

### Same ecosystem

- [adler is unmaintained](rust.crate.adler.unmaintained.html)
- [aes-ctr is unmaintained](rust.crate.aes-ctr.unmaintained.html)
- [ansi_term is no longer maintained](rust.crate.ansi-term.unmaintained.html)
- [atty is no longer maintained](rust.crate.atty.unmaintained.html)
- [failure is no longer maintained](rust.crate.failure.unmaintained.html)
- [instant is unmaintained](rust.crate.instant.unmaintained.html)
- [paste is unmaintained](rust.crate.paste.unmaintained.html)
- [tempdir is no longer maintained](rust.crate.tempdir.unmaintained.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.toolchain.end-of-support-1.99-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.99-and-older.html",
      "url": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.99-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.99-and-older.html",
      "headline": "Rust 1.99 is no longer supported — dates, impact, migration",
      "description": "The Rust project only provides support and security updates for the most recent stable release, so a release line is unsupported once the next stable release ships.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-support",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Rust 1.99 is no longer supported",
        "identifier": "pkg:github/rust-lang/rust"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Rust security policy",
          "url": "https://www.rust-lang.org/policies/security"
        },
        {
          "@type": "CreativeWork",
          "name": "Rust release notes (release dates)",
          "url": "https://github.com/rust-lang/rust/blob/master/RELEASES.md"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/rust.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.99-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.99-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/rust-lang/rust?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-12. Affected versions: vers:semver/>=1.99.0|\u003c1.100.0. Source: Rust security policy (https://www.rust-lang.org/policies/security)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/rust-lang/rust?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "The latest stable Rust release"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/rust-lang/rust?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/rust-lang/rust."
          }
        }
      ]
    }
  ]
}
</script>
