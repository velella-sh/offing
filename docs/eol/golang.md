---
title: "Is Go end of life? — versions, dates, sources"
description: "Some Go releases are end of life. The asynctimerchan GODEBUG setting is removed. The source gives no day."
permalink: "/eol/golang.html"
canonical_url: "https://velella.sh/offing/eol/golang.html"
---

# Is Go end of life?

**Some Go releases are end of life.** The asynctimerchan GODEBUG setting is removed. The source gives no day. This page lists 8 reviewed lifecycle rules for `pkg:generic/golang`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/golang
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [The asynctimerchan GODEBUG setting is removed](../rules/go.godebug.asynctimerchan.removed.html) | Removed | The source gives no day | `vers:golang/>=1.27.0` | [Go 1.27 release notes: Runtime](https://go.dev/doc/go1.27#runtime) |
| [Go 1.25 is no longer supported](../rules/go.runtime.end-of-support-1.25.html) | End of support | 2026-08-19 | `vers:golang/>=1.25.0\|<1.26.0` | [Go release history and support policy](https://go.dev/doc/devel/release) |
| [Go 1.24 is no longer supported](../rules/go.runtime.end-of-support-1.24.html) | End of support | 2026-02-10 | `vers:golang/>=1.24.0\|<1.25.0` | [Go release history and support policy](https://go.dev/doc/devel/release) |
| [Go 1.23 is no longer supported](../rules/go.runtime.end-of-support-1.23.html) | End of support | 2025-08-12 | `vers:golang/>=1.23.0\|<1.24.0` | [Go release history and support policy](https://go.dev/doc/devel/release) |
| [Go 1.22 is no longer supported](../rules/go.runtime.end-of-support-1.22.html) | End of support | 2025-02-11 | `vers:golang/>=1.22.0\|<1.23.0` | [Go release history and support policy](https://go.dev/doc/devel/release) |
| [Go 1.21 is no longer supported](../rules/go.runtime.end-of-support-1.21.html) | End of support | 2024-08-13 | `vers:golang/>=1.21.0\|<1.22.0` | [Go release history and support policy](https://go.dev/doc/devel/release) |
| [Go 1.20 and older are no longer supported](../rules/go.runtime.end-of-support-1.20-and-older.html) | End of support | 2024-02-06 | `vers:golang/<1.21.0` | [Go release history and support policy](https://go.dev/doc/devel/release) |
| [The io/ioutil package is deprecated](../rules/go.api.io-ioutil.deprecated.html) | Deprecated | The source gives no day | `vers:golang/>=1.16.0` | [Go 1.16 release notes: Deprecation of io/ioutil](https://go.dev/doc/go1.16#ioutil) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/golang.html#faq",
  "url": "https://velella.sh/offing/eol/golang.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Go end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Go releases are end of life. The asynctimerchan GODEBUG setting is removed. The source gives no day. This page lists 8 reviewed lifecycle rules for pkg:generic/golang, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Go?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/golang."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Go dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
