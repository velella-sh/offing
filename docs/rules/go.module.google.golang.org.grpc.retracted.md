---
title: "google.golang.org/grpc versions retracted by its author — dates, impact, migration"
description: "v1.74.0 through v1.74.1: v1.74.0 was published prematurely with known issues.."
layout: doc
permalink: "/rules/go.module.google.golang.org.grpc.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.google.golang.org.grpc.retracted.html"
image: "/assets/og/go.module.google.golang.org.grpc.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.google.golang.org.grpc.retracted.json"
---

# google.golang.org/grpc versions retracted by its author

**Deprecated.** The source gives no day. Source: [google.golang.org/grpc v1.85.0 go.mod](https://proxy.golang.org/google.golang.org/grpc/@v/v1.85.0.mod).

Check a version:

```bash
offing check pkg:golang/google.golang.org/grpc
```

v1.74.0 through v1.74.1: v1.74.0 was published prematurely with known issues..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/google.golang.org/grpc` |
| Affected versions | `vers:golang/>=v1.74.0\|<=v1.74.1` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.google.golang.org.grpc.retracted` |

## Sources

- [google.golang.org/grpc v1.85.0 go.mod](https://proxy.golang.org/google.golang.org/grpc/@v/v1.85.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.google.golang.org.grpc.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.google.golang.org.grpc.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.google.golang.org.grpc.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.google.golang.org.grpc.retracted.html",
      "headline": "google.golang.org/grpc versions retracted by its author — dates, impact, migration",
      "description": "v1.74.0 through v1.74.1: v1.74.0 was published prematurely with known issues..",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "google.golang.org/grpc versions retracted by its author",
        "identifier": "pkg:golang/google.golang.org/grpc"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "google.golang.org/grpc v1.85.0 go.mod",
          "url": "https://proxy.golang.org/google.golang.org/grpc/@v/v1.85.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.google.golang.org.grpc.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.google.golang.org.grpc.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/google.golang.org/grpc?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v1.74.0|\u003c=v1.74.1. Source: google.golang.org/grpc v1.85.0 go.mod (https://proxy.golang.org/google.golang.org/grpc/@v/v1.85.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/google.golang.org/grpc?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/google.golang.org/grpc."
          }
        }
      ]
    }
  ]
}
</script>
