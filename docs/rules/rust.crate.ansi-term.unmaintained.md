---
title: "ansi_term is no longer maintained — dates, impact, migration"
description: "The maintainer has advised that ansi_term is deprecated and will not receive any maintenance."
layout: doc
permalink: "/rules/rust.crate.ansi-term.unmaintained.html"
canonical_url: "https://velella.sh/offing/rules/rust.crate.ansi-term.unmaintained.html"
image: "/assets/og/rust.crate.ansi-term.unmaintained.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/rust.crate.ansi-term.unmaintained.json"
---

# ansi_term is no longer maintained

**Deprecated.** The source gives no day. Replacement: A maintained terminal-styling crate (the advisory lists unvetted alternatives such as anstyle, nu-ansi-term, owo-colors, and console). Source: [RustSec advisory RUSTSEC-2021-0139](https://rustsec.org/advisories/RUSTSEC-2021-0139.html).

Check a version:

```bash
offing check pkg:cargo/ansi_term
```

The maintainer has advised that ansi_term is deprecated and will not receive any maintenance.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:cargo/ansi_term` |
| Affected versions | `vers:cargo/*` |
| Date from the source | The source gives no day |
| Replacement | A maintained terminal-styling crate (the advisory lists unvetted alternatives such as anstyle, nu-ansi-term, owo-colors, and console) |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-01-20 (45 days after the last review) |
| Rule ID | `rust.crate.ansi-term.unmaintained` |

## Sources

- [RustSec advisory RUSTSEC-2021-0139](https://rustsec.org/advisories/RUSTSEC-2021-0139.html) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep the same colors and styles in terminal output.

**Steps**

1. **Replace ansi_term.** Replace ansi_term with a maintained styling crate (the advisory lists anstyle, nu-ansi-term, owo-colors, and console as unvetted options) and update `Style`, `Colour`, and `ANSIString` uses.

**Verification**

- `cargo build --all-targets && cargo test`: Build and test after the styling change.

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [adler is unmaintained](rust.crate.adler.unmaintained.html)
- [atty is no longer maintained](rust.crate.atty.unmaintained.html)
- [failure is no longer maintained](rust.crate.failure.unmaintained.html)
- [instant is unmaintained](rust.crate.instant.unmaintained.html)
- [paste is unmaintained](rust.crate.paste.unmaintained.html)
- [tempdir is no longer maintained](rust.crate.tempdir.unmaintained.html)
- [Rust 1.100.0 is no longer supported](rust.toolchain.end-of-support-1.100.0.html)
- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)


## Data

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.crate.ansi-term.unmaintained`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.crate.ansi-term.unmaintained.html",
      "url": "https://velella.sh/offing/rules/rust.crate.ansi-term.unmaintained.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.crate.ansi-term.unmaintained.html",
      "headline": "ansi_term is no longer maintained — dates, impact, migration",
      "description": "The maintainer has advised that ansi_term is deprecated and will not receive any maintenance.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "ansi_term is no longer maintained",
        "identifier": "pkg:cargo/ansi_term"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "RustSec advisory RUSTSEC-2021-0139",
          "url": "https://rustsec.org/advisories/RUSTSEC-2021-0139.html"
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
      "@id": "https://velella.sh/offing/rules/rust.crate.ansi-term.unmaintained.html#faq",
      "url": "https://velella.sh/offing/rules/rust.crate.ansi-term.unmaintained.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:cargo/ansi_term?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:cargo/*. Source: RustSec advisory RUSTSEC-2021-0139 (https://rustsec.org/advisories/RUSTSEC-2021-0139.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:cargo/ansi_term?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A maintained terminal-styling crate (the advisory lists unvetted alternatives such as anstyle, nu-ansi-term, owo-colors, and console)"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:cargo/ansi_term?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:cargo/ansi_term."
          }
        }
      ]
    }
  ]
}
</script>
