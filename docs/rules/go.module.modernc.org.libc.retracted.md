---
title: "modernc.org/libc versions retracted by its author — dates, impact, migration"
description: "v1.43.0: no rationale in go.mod. v1.67.5: no rationale in go.mod. v1.74.2: freeaddrinfo leaks a locked ___lock entry; deadlocks name resolution, fixed in v1.74.4."
layout: doc
permalink: "/rules/go.module.modernc.org.libc.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.modernc.org.libc.retracted.html"
image: "/assets/og/go.module.modernc.org.libc.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.modernc.org.libc.retracted.json"
---

# modernc.org/libc versions retracted by its author

**Deprecated.** The source gives no day. Source: [modernc.org/libc v1.83.0 go.mod](https://proxy.golang.org/modernc.org/libc/@v/v1.83.0.mod).

Check a version:

```bash
offing check pkg:golang/modernc.org/libc
```

v1.43.0: no rationale in go.mod. v1.67.5: no rationale in go.mod. v1.74.2: freeaddrinfo leaks a locked ___lock entry; deadlocks name resolution, fixed in v1.74.4. v1.74.3: freeaddrinfo leaks a locked ___lock entry; deadlocks name resolution, fixed in v1.74.4. v1.77.0: Xnanf calls itself on linux; nan() and strtod or scanf of "nan" crash with a stack overflow.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/modernc.org/libc` |
| Affected versions | `vers:golang/v1.43.0\|v1.67.5\|v1.74.2\|v1.74.3\|v1.77.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.modernc.org.libc.retracted` |

## Sources

- [modernc.org/libc v1.83.0 go.mod](https://proxy.golang.org/modernc.org/libc/@v/v1.83.0.mod) (accessed 2026-12-05)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The io/ioutil package is deprecated](go.api.io-ioutil.deprecated.html)
- [The asynctimerchan GODEBUG setting is removed](go.godebug.asynctimerchan.removed.html)
- [charm.land/bubbletea/v2 versions retracted by its author](go.module.charm.land.bubbletea.v2.retracted.html)
- [charm.land/lipgloss/v2 versions retracted by its author](go.module.charm.land.lipgloss.v2.retracted.html)
- [cloud.google.com/go/pubsub is deprecated](go.module.cloud.google.com.go.pubsub.deprecated.html)
- [cloud.google.com/go/spanner versions retracted by its author](go.module.cloud.google.com.go.spanner.retracted.html)
- [cloud.google.com/go/storage versions retracted by its author](go.module.cloud.google.com.go.storage.retracted.html)
- [connectrpc.com/connect versions retracted by its author](go.module.connectrpc.com.connect.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.modernc.org.libc.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.modernc.org.libc.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.modernc.org.libc.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.modernc.org.libc.retracted.html",
      "headline": "modernc.org/libc versions retracted by its author — dates, impact, migration",
      "description": "v1.43.0: no rationale in go.mod. v1.67.5: no rationale in go.mod. v1.74.2: freeaddrinfo leaks a locked ___lock entry; deadlocks name resolution, fixed in v1.74.4.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "modernc.org/libc versions retracted by its author",
        "identifier": "pkg:golang/modernc.org/libc"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "modernc.org/libc v1.83.0 go.mod",
          "url": "https://proxy.golang.org/modernc.org/libc/@v/v1.83.0.mod"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/go.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/go.module.modernc.org.libc.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.modernc.org.libc.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/modernc.org/libc?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v1.43.0|v1.67.5|v1.74.2|v1.74.3|v1.77.0. Source: modernc.org/libc v1.83.0 go.mod (https://proxy.golang.org/modernc.org/libc/@v/v1.83.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/modernc.org/libc?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/modernc.org/libc."
          }
        }
      ]
    }
  ]
}
</script>
