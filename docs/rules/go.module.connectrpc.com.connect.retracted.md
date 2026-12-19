---
title: "connectrpc.com/connect versions retracted by its author — dates, impact, migration"
description: "v1.10.0: module cache poisoned, use v1.10.1. v1.9.0: module cache poisoned, use v1.9.1."
layout: doc
permalink: "/rules/go.module.connectrpc.com.connect.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.connectrpc.com.connect.retracted.html"
image: "/assets/og/go.module.connectrpc.com.connect.retracted.svg"
review_date: "2026-12-16"
last_modified_at: "2026-12-16"
json_twin: "/rules/go.module.connectrpc.com.connect.retracted.json"
---

# connectrpc.com/connect versions retracted by its author

**Deprecated.** The source gives no day. Source: [connectrpc.com/connect v1.21.1 go.mod](https://proxy.golang.org/connectrpc.com/connect/@v/v1.21.1.mod).

Check a version:

```bash
offing check pkg:golang/connectrpc.com/connect
```

v1.10.0: module cache poisoned, use v1.10.1. v1.9.0: module cache poisoned, use v1.9.1.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/connectrpc.com/connect` |
| Affected versions | `vers:golang/v1.9.0\|v1.10.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-16 by ebb-gates@17, drafted by the `go-2` importer |
| Review due | 2027-06-14 (180 days after the last review) |
| Rule ID | `go.module.connectrpc.com.connect.retracted` |

## Sources

- [connectrpc.com/connect v1.21.1 go.mod](https://proxy.golang.org/connectrpc.com/connect/@v/v1.21.1.mod) (accessed 2026-12-16)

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
- [connectrpc.com/grpchealth versions retracted by its author](go.module.connectrpc.com.grpchealth.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.connectrpc.com.connect.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.connectrpc.com.connect.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.connectrpc.com.connect.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.connectrpc.com.connect.retracted.html",
      "headline": "connectrpc.com/connect versions retracted by its author — dates, impact, migration",
      "description": "v1.10.0: module cache poisoned, use v1.10.1. v1.9.0: module cache poisoned, use v1.9.1.",
      "inLanguage": "en",
      "dateModified": "2026-12-16",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "connectrpc.com/connect versions retracted by its author",
        "identifier": "pkg:golang/connectrpc.com/connect"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "connectrpc.com/connect v1.21.1 go.mod",
          "url": "https://proxy.golang.org/connectrpc.com/connect/@v/v1.21.1.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.connectrpc.com.connect.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.connectrpc.com.connect.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/connectrpc.com/connect?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v1.9.0|v1.10.0. Source: connectrpc.com/connect v1.21.1 go.mod (https://proxy.golang.org/connectrpc.com/connect/@v/v1.21.1.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/connectrpc.com/connect?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/connectrpc.com/connect."
          }
        }
      ]
    }
  ]
}
</script>
