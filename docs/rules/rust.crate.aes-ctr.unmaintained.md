---
title: "aes-ctr is unmaintained — dates, impact, migration"
description: "RustSec advisory RUSTSEC-2021-0061 marks the aes-ctr crate as unmaintained."
layout: doc
permalink: "/rules/rust.crate.aes-ctr.unmaintained.html"
canonical_url: "https://velella.sh/offing/rules/rust.crate.aes-ctr.unmaintained.html"
image: "/assets/og/rust.crate.aes-ctr.unmaintained.svg"
review_date: "2026-12-15"
last_modified_at: "2026-12-15"
json_twin: "/rules/rust.crate.aes-ctr.unmaintained.json"
---

# aes-ctr is unmaintained

**Deprecated.** The source gives no day. Source: [RustSec advisory RUSTSEC-2021-0061 (OSV response)](https://api.osv.dev/v1/vulns/RUSTSEC-2021-0061).

Check a version:

```bash
offing check pkg:cargo/aes-ctr
```

RustSec advisory RUSTSEC-2021-0061 marks the aes-ctr crate as unmaintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:cargo/aes-ctr` |
| Affected versions | `vers:cargo/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-14 |
| Reviewed | 2026-12-15 by ebb-gates@17, drafted by the `rust-2` importer |
| Review due | 2027-01-29 (45 days after the last review) |
| Rule ID | `rust.crate.aes-ctr.unmaintained` |

## Sources

- [RustSec advisory RUSTSEC-2021-0061 (OSV response)](https://api.osv.dev/v1/vulns/RUSTSEC-2021-0061) (accessed 2026-12-15)
- [aes-ctr on crates.io](https://crates.io/api/v1/crates/aes-ctr) (accessed 2026-12-15)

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
- [tempdir is no longer maintained](rust.crate.tempdir.unmaintained.html)
- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.crate.aes-ctr.unmaintained`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.crate.aes-ctr.unmaintained.html",
      "url": "https://velella.sh/offing/rules/rust.crate.aes-ctr.unmaintained.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.crate.aes-ctr.unmaintained.html",
      "headline": "aes-ctr is unmaintained — dates, impact, migration",
      "description": "RustSec advisory RUSTSEC-2021-0061 marks the aes-ctr crate as unmaintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-15",
      "keywords": [
        "deprecated",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "aes-ctr is unmaintained",
        "identifier": "pkg:cargo/aes-ctr"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RustSec advisory RUSTSEC-2021-0061 (OSV response)",
          "url": "https://api.osv.dev/v1/vulns/RUSTSEC-2021-0061"
        },
        {
          "@type": "CreativeWork",
          "name": "aes-ctr on crates.io",
          "url": "https://crates.io/api/v1/crates/aes-ctr"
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
      "@id": "https://velella.sh/offing/rules/rust.crate.aes-ctr.unmaintained.html#faq",
      "url": "https://velella.sh/offing/rules/rust.crate.aes-ctr.unmaintained.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:cargo/aes-ctr?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:cargo/*. Source: RustSec advisory RUSTSEC-2021-0061 (OSV response) (https://api.osv.dev/v1/vulns/RUSTSEC-2021-0061)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:cargo/aes-ctr?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:cargo/aes-ctr."
          }
        }
      ]
    }
  ]
}
</script>
