---
title: "instant is unmaintained — dates, impact, migration"
description: "RustSec advisory RUSTSEC-2024-0384 marks the instant crate as unmaintained."
layout: doc
permalink: "/rules/rust.crate.instant.unmaintained.html"
canonical_url: "https://velella.sh/offing/rules/rust.crate.instant.unmaintained.html"
image: "/assets/og/rust.crate.instant.unmaintained.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/rust.crate.instant.unmaintained.json"
---

# instant is unmaintained

**Deprecated.** The source gives no day. Replacement: web-time. Source: [RustSec advisory RUSTSEC-2024-0384 (OSV response)](https://api.osv.dev/v1/vulns/RUSTSEC-2024-0384).

Check a version:

```bash
offing check pkg:cargo/instant
```

RustSec advisory RUSTSEC-2024-0384 marks the instant crate as unmaintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:cargo/instant` |
| Affected versions | `vers:cargo/*` |
| Date from the source | The source gives no day |
| Replacement | web-time |
| Evidence last seen | 2026-12-09 |
| Reviewed | 2026-12-09 by ebb-gates@7, drafted by the `rust-2` importer |
| Review due | 2027-01-23 (45 days after the last review) |
| Rule ID | `rust.crate.instant.unmaintained` |

## Sources

- [RustSec advisory RUSTSEC-2024-0384 (OSV response)](https://api.osv.dev/v1/vulns/RUSTSEC-2024-0384) (accessed 2026-12-09)
- [instant on crates.io](https://crates.io/api/v1/crates/instant) (accessed 2026-12-09)

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [adler is unmaintained](rust.crate.adler.unmaintained.html)
- [ansi_term is no longer maintained](rust.crate.ansi-term.unmaintained.html)
- [atty is no longer maintained](rust.crate.atty.unmaintained.html)
- [failure is no longer maintained](rust.crate.failure.unmaintained.html)
- [paste is unmaintained](rust.crate.paste.unmaintained.html)
- [tempdir is no longer maintained](rust.crate.tempdir.unmaintained.html)
- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)
- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.crate.instant.unmaintained`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.crate.instant.unmaintained.html",
      "url": "https://velella.sh/offing/rules/rust.crate.instant.unmaintained.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.crate.instant.unmaintained.html",
      "headline": "instant is unmaintained — dates, impact, migration",
      "description": "RustSec advisory RUSTSEC-2024-0384 marks the instant crate as unmaintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "instant is unmaintained",
        "identifier": "pkg:cargo/instant"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RustSec advisory RUSTSEC-2024-0384 (OSV response)",
          "url": "https://api.osv.dev/v1/vulns/RUSTSEC-2024-0384"
        },
        {
          "@type": "CreativeWork",
          "name": "instant on crates.io",
          "url": "https://crates.io/api/v1/crates/instant"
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
      "@id": "https://velella.sh/offing/rules/rust.crate.instant.unmaintained.html#faq",
      "url": "https://velella.sh/offing/rules/rust.crate.instant.unmaintained.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:cargo/instant?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:cargo/*. Source: RustSec advisory RUSTSEC-2024-0384 (OSV response) (https://api.osv.dev/v1/vulns/RUSTSEC-2024-0384)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:cargo/instant?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "web-time"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:cargo/instant?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:cargo/instant."
          }
        }
      ]
    }
  ]
}
</script>
