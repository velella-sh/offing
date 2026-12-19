---
title: "Rust 1.100.0 is no longer supported — dates, impact, migration"
description: "The Rust project only provides support and security updates for the most recent stable release. Rust 1.100.1 was published on 2026-11-27, superseding 1.100.0."
layout: doc
permalink: "/rules/rust.toolchain.end-of-support-1.100.0.html"
canonical_url: "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.100.0.html"
image: "/assets/og/rust.toolchain.end-of-support-1.100.0.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/rust.toolchain.end-of-support-1.100.0.json"
---

# Rust 1.100.0 is no longer supported

**End of support** as of 2026-11-27. Replacement: Rust 1.100.1 or later. Source: [Rust security policy](https://www.rust-lang.org/policies/security).

Check a version:

```bash
offing check pkg:github/rust-lang/rust
```

The Rust project only provides support and security updates for the most recent stable release. Rust 1.100.1 was published on 2026-11-27, superseding 1.100.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | medium |
| Ecosystem | `rust` |
| Component | `pkg:github/rust-lang/rust` |
| Affected versions | `vers:semver/1.100.0` |
| Date from the source | 2026-11-27 |
| Replacement | Rust 1.100.1 or later |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent |
| Review due | 2027-01-20 (45 days after the last review) |
| Rule ID | `rust.toolchain.end-of-support-1.100.0` |

## Sources

- [Rust security policy](https://www.rust-lang.org/policies/security) (accessed 2026-12-06)
- [Announcing Rust 1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep the toolchain in rust-toolchain(.toml), CI, and container images on the latest stable release.

**Steps**

1. **Raise the pinned toolchain.** Update the pinned toolchain from 1.100.0 to 1.100.1 or `stable`.

**Verification**

- `rustc --version`: Confirm the active toolchain is 1.100.1 or newer.

## Detected by

The `rust` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Rust 1.98 and older are no longer supported](rust.toolchain.end-of-support-1.98-and-older.html)
- [Rust 1.99 is no longer supported](rust.toolchain.end-of-support-1.99-and-older.html)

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

This page is generated from [`registry/rust.json`](https://github.com/velella-sh/offing/blob/main/registry/rust.json), rule `rust.toolchain.end-of-support-1.100.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.100.0.html",
      "url": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.100.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.100.0.html",
      "headline": "Rust 1.100.0 is no longer supported — dates, impact, migration",
      "description": "The Rust project only provides support and security updates for the most recent stable release. Rust 1.100.1 was published on 2026-11-27, superseding 1.100.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "rust",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "Rust 1.100.0 is no longer supported",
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
          "name": "Announcing Rust 1.100.1",
          "url": "https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/"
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
      "@id": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.100.0.html#faq",
      "url": "https://velella.sh/offing/rules/rust.toolchain.end-of-support-1.100.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/rust-lang/rust?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-11-27. Affected versions: vers:semver/1.100.0. Source: Rust security policy (https://www.rust-lang.org/policies/security)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/rust-lang/rust?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Rust 1.100.1 or later"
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
