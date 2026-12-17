---
title: "paste is unmaintained — dates, impact, migration"
description: "RustSec advisory RUSTSEC-2024-0436 marks the paste crate as unmaintained."
layout: doc
permalink: "/rules/rust.crate.paste.unmaintained.html"
canonical_url: "https://velella.sh/offing/rules/rust.crate.paste.unmaintained.html"
image: "/assets/og/rust.crate.paste.unmaintained.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/rust.crate.paste.unmaintained.json"
---

# paste is unmaintained

**Deprecated.** The source gives no day. Source: [RustSec advisory RUSTSEC-2024-0436 (OSV response)](https://api.osv.dev/v1/vulns/RUSTSEC-2024-0436).

Check a version:

```bash
offing check pkg:cargo/paste
```

RustSec advisory RUSTSEC-2024-0436 marks the paste crate as unmaintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:cargo/paste` |
| Affected versions | `vers:cargo/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-09 |
| Reviewed | 2026-12-09 by ebb-gates@7, drafted by the `rust-2` importer |
| Review due | 2027-01-23 (45 days after the last review) |
| Rule ID | `rust.crate.paste.unmaintained` |

## Sources

- [RustSec advisory RUSTSEC-2024-0436 (OSV response)](https://api.osv.dev/v1/vulns/RUSTSEC-2024-0436) (accessed 2026-12-09)
- [paste on crates.io](https://crates.io/api/v1/crates/paste) (accessed 2026-12-09)

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [adler is unmaintained](rust.crate.adler.unmaintained.html)
- [ansi_term is no longer maintained](rust.crate.ansi-term.unmaintained.html)
- [atty is no longer maintained](rust.crate.atty.unmaintained.html)
- [failure is no longer maintained](rust.crate.failure.unmaintained.html)
- [instant is unmaintained](rust.crate.instant.unmaintained.html)
- [tempdir is no longer maintained](rust.crate.tempdir.unmaintained.html)
- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)
- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.crate.paste.unmaintained`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.crate.paste.unmaintained.html",
      "url": "https://velella.sh/offing/rules/rust.crate.paste.unmaintained.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.crate.paste.unmaintained.html",
      "headline": "paste is unmaintained — dates, impact, migration",
      "description": "RustSec advisory RUSTSEC-2024-0436 marks the paste crate as unmaintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "paste is unmaintained",
        "identifier": "pkg:cargo/paste"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RustSec advisory RUSTSEC-2024-0436 (OSV response)",
          "url": "https://api.osv.dev/v1/vulns/RUSTSEC-2024-0436"
        },
        {
          "@type": "CreativeWork",
          "name": "paste on crates.io",
          "url": "https://crates.io/api/v1/crates/paste"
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
      "@id": "https://velella.sh/offing/rules/rust.crate.paste.unmaintained.html#faq",
      "url": "https://velella.sh/offing/rules/rust.crate.paste.unmaintained.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:cargo/paste?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:cargo/*. Source: RustSec advisory RUSTSEC-2024-0436 (OSV response) (https://api.osv.dev/v1/vulns/RUSTSEC-2024-0436)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:cargo/paste?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:cargo/paste."
          }
        }
      ]
    }
  ]
}
</script>
