---
title: "failure is no longer maintained — dates, impact, migration"
description: "The failure crate is officially end-of-life: its former maintainer marked it deprecated and announced there will be no further updates or maintenance."
layout: doc
permalink: "/rules/rust.crate.failure.unmaintained.html"
canonical_url: "https://velella.sh/offing/rules/rust.crate.failure.unmaintained.html"
image: "/assets/og/rust.crate.failure.unmaintained.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/rust.crate.failure.unmaintained.json"
---

# failure is no longer maintained

**Deprecated.** The source gives no day. Replacement: anyhow, eyre, fehler, or snafu. Source: [RustSec advisory RUSTSEC-2020-0036](https://rustsec.org/advisories/RUSTSEC-2020-0036.html).

Check a version:

```bash
offing check pkg:cargo/failure
```

The failure crate is officially end-of-life: its former maintainer marked it deprecated and announced there will be no further updates or maintenance.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:cargo/failure` |
| Affected versions | `vers:cargo/*` |
| Date from the source | The source gives no day |
| Replacement | anyhow, eyre, fehler, or snafu |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-01-20 (45 days after the last review) |
| Rule ID | `rust.crate.failure.unmaintained` |

## Sources

- [RustSec advisory RUSTSEC-2020-0036](https://rustsec.org/advisories/RUSTSEC-2020-0036.html) (accessed 2026-12-06)
- [failure maintainer deprecation notice](https://github.com/rust-lang-nursery/failure/blob/135e2a3b9af422d9a9dc37ce7c69354c9b36e94b/README.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep error types, `Display` output, and public error conversions stable for callers of this crate.

**Steps**

1. **Replace failure.** Replace failure with anyhow for application errors or thiserror/snafu for library error types, and update `Fail` derives, `failure::Error`, and `format_err!` uses.

**Verification**

- `cargo build --all-targets && cargo test`: Build and test after the error-handling change.

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [adler is unmaintained](rust.crate.adler.unmaintained.html)
- [ansi_term is no longer maintained](rust.crate.ansi-term.unmaintained.html)
- [atty is no longer maintained](rust.crate.atty.unmaintained.html)
- [instant is unmaintained](rust.crate.instant.unmaintained.html)
- [paste is unmaintained](rust.crate.paste.unmaintained.html)
- [tempdir is no longer maintained](rust.crate.tempdir.unmaintained.html)
- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)
- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.crate.failure.unmaintained`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.crate.failure.unmaintained.html",
      "url": "https://velella.sh/offing/rules/rust.crate.failure.unmaintained.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.crate.failure.unmaintained.html",
      "headline": "failure is no longer maintained — dates, impact, migration",
      "description": "The failure crate is officially end-of-life: its former maintainer marked it deprecated and announced there will be no further updates or maintenance.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "failure is no longer maintained",
        "identifier": "pkg:cargo/failure"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RustSec advisory RUSTSEC-2020-0036",
          "url": "https://rustsec.org/advisories/RUSTSEC-2020-0036.html"
        },
        {
          "@type": "CreativeWork",
          "name": "failure maintainer deprecation notice",
          "url": "https://github.com/rust-lang-nursery/failure/blob/135e2a3b9af422d9a9dc37ce7c69354c9b36e94b/README.md"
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
      "@id": "https://velella.sh/offing/rules/rust.crate.failure.unmaintained.html#faq",
      "url": "https://velella.sh/offing/rules/rust.crate.failure.unmaintained.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:cargo/failure?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:cargo/*. Source: RustSec advisory RUSTSEC-2020-0036 (https://rustsec.org/advisories/RUSTSEC-2020-0036.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:cargo/failure?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "anyhow, eyre, fehler, or snafu"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:cargo/failure?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:cargo/failure."
          }
        }
      ]
    }
  ]
}
</script>
