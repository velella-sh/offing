---
title: "cloud.google.com/go/storage versions retracted by its author — dates, impact, migration"
description: "v1.25.0 through v1.27.0: due to https://github.com/googleapis/google-cloud-go/issues/6857."
layout: doc
permalink: "/rules/go.module.cloud.google.com.go.storage.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.cloud.google.com.go.storage.retracted.html"
image: "/assets/og/go.module.cloud.google.com.go.storage.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.cloud.google.com.go.storage.retracted.json"
---

# cloud.google.com/go/storage versions retracted by its author

**Deprecated.** The source gives no day. Source: [cloud.google.com/go/storage v1.71.1 go.mod](https://proxy.golang.org/cloud.google.com/go/storage/@v/v1.71.1.mod).

Check a version:

```bash
offing check pkg:golang/cloud.google.com/go/storage
```

v1.25.0 through v1.27.0: due to https://github.com/googleapis/google-cloud-go/issues/6857.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/cloud.google.com/go/storage` |
| Affected versions | `vers:golang/>=v1.25.0\|<=v1.27.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.cloud.google.com.go.storage.retracted` |

## Sources

- [cloud.google.com/go/storage v1.71.1 go.mod](https://proxy.golang.org/cloud.google.com/go/storage/@v/v1.71.1.mod) (accessed 2026-12-05)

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
- [connectrpc.com/connect versions retracted by its author](go.module.connectrpc.com.connect.retracted.html)
- [connectrpc.com/grpchealth versions retracted by its author](go.module.connectrpc.com.grpchealth.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.cloud.google.com.go.storage.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.storage.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.storage.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.storage.retracted.html",
      "headline": "cloud.google.com/go/storage versions retracted by its author — dates, impact, migration",
      "description": "v1.25.0 through v1.27.0: due to https://github.com/googleapis/google-cloud-go/issues/6857.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "cloud.google.com/go/storage versions retracted by its author",
        "identifier": "pkg:golang/cloud.google.com/go/storage"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "cloud.google.com/go/storage v1.71.1 go.mod",
          "url": "https://proxy.golang.org/cloud.google.com/go/storage/@v/v1.71.1.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.storage.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.storage.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/cloud.google.com/go/storage?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v1.25.0|\u003c=v1.27.0. Source: cloud.google.com/go/storage v1.71.1 go.mod (https://proxy.golang.org/cloud.google.com/go/storage/@v/v1.71.1.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/cloud.google.com/go/storage?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/cloud.google.com/go/storage."
          }
        }
      ]
    }
  ]
}
</script>
