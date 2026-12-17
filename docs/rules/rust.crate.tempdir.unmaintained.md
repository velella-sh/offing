---
title: "tempdir is no longer maintained — dates, impact, migration"
description: "The tempdir crate has been deprecated and its functionality merged into tempfile."
layout: doc
permalink: "/rules/rust.crate.tempdir.unmaintained.html"
canonical_url: "https://velella.sh/offing/rules/rust.crate.tempdir.unmaintained.html"
image: "/assets/og/rust.crate.tempdir.unmaintained.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/rust.crate.tempdir.unmaintained.json"
---

# tempdir is no longer maintained

**Deprecated.** The source gives no day. Replacement: tempfile. Source: [RustSec advisory RUSTSEC-2018-0017](https://rustsec.org/advisories/RUSTSEC-2018-0017.html).

Check a version:

```bash
offing check pkg:cargo/tempdir
```

The tempdir crate has been deprecated and its functionality merged into tempfile.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:cargo/tempdir` |
| Affected versions | `vers:cargo/*` |
| Date from the source | The source gives no day |
| Replacement | tempfile |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-01-20 (45 days after the last review) |
| Rule ID | `rust.crate.tempdir.unmaintained` |

## Sources

- [RustSec advisory RUSTSEC-2018-0017](https://rustsec.org/advisories/RUSTSEC-2018-0017.html) (accessed 2026-12-06)
- [tempdir maintainer deprecation and migration notice](https://github.com/rust-lang-deprecated/tempdir/blob/403f918d9f3708ca144c727d20d2c1f8738767fc/README.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep temporary directories cleaned up on drop, as before.

**Steps**

1. **Replace tempdir with tempfile.** Replace the tempdir dependency with tempfile and change `TempDir::new(prefix)` calls to `tempfile::tempdir()` or `tempfile::Builder`.

**Verification**

- `cargo build --all-targets && cargo test`: Build and run the tests that create temporary directories.

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [adler is unmaintained](rust.crate.adler.unmaintained.html)
- [ansi_term is no longer maintained](rust.crate.ansi-term.unmaintained.html)
- [atty is no longer maintained](rust.crate.atty.unmaintained.html)
- [failure is no longer maintained](rust.crate.failure.unmaintained.html)
- [instant is unmaintained](rust.crate.instant.unmaintained.html)
- [paste is unmaintained](rust.crate.paste.unmaintained.html)
- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)
- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.crate.tempdir.unmaintained`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.crate.tempdir.unmaintained.html",
      "url": "https://velella.sh/offing/rules/rust.crate.tempdir.unmaintained.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.crate.tempdir.unmaintained.html",
      "headline": "tempdir is no longer maintained — dates, impact, migration",
      "description": "The tempdir crate has been deprecated and its functionality merged into tempfile.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "tempdir is no longer maintained",
        "identifier": "pkg:cargo/tempdir"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RustSec advisory RUSTSEC-2018-0017",
          "url": "https://rustsec.org/advisories/RUSTSEC-2018-0017.html"
        },
        {
          "@type": "CreativeWork",
          "name": "tempdir maintainer deprecation and migration notice",
          "url": "https://github.com/rust-lang-deprecated/tempdir/blob/403f918d9f3708ca144c727d20d2c1f8738767fc/README.md"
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
      "@id": "https://velella.sh/offing/rules/rust.crate.tempdir.unmaintained.html#faq",
      "url": "https://velella.sh/offing/rules/rust.crate.tempdir.unmaintained.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:cargo/tempdir?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:cargo/*. Source: RustSec advisory RUSTSEC-2018-0017 (https://rustsec.org/advisories/RUSTSEC-2018-0017.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:cargo/tempdir?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "tempfile"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:cargo/tempdir?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:cargo/tempdir."
          }
        }
      ]
    }
  ]
}
</script>
