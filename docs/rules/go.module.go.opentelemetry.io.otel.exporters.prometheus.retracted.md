---
title: "go.opentelemetry.io/otel/exporters/prometheus versions retracted by its author — dates, impact, migration"
description: "v0.59.0: v0.59.0 produces incorrect metric names when bracketed units are used. https://github.com/open-telemetry/opentelemetry-go/issues/7039."
layout: doc
permalink: "/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html"
image: "/assets/og/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.json"
---

# go.opentelemetry.io/otel/exporters/prometheus versions retracted by its author

**Deprecated.** The source gives no day. Source: [go.opentelemetry.io/otel/exporters/prometheus v0.70.0 go.mod](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/prometheus/@v/v0.70.0.mod).

Check a version:

```bash
offing check pkg:golang/go.opentelemetry.io/otel/exporters/prometheus
```

v0.59.0: v0.59.0 produces incorrect metric names when bracketed units are used. https://github.com/open-telemetry/opentelemetry-go/issues/7039.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/go.opentelemetry.io/otel/exporters/prometheus` |
| Affected versions | `vers:golang/v0.59.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted` |

## Sources

- [go.opentelemetry.io/otel/exporters/prometheus v0.70.0 go.mod](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/prometheus/@v/v0.70.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html",
      "headline": "go.opentelemetry.io/otel/exporters/prometheus versions retracted by its author — dates, impact, migration",
      "description": "v0.59.0: v0.59.0 produces incorrect metric names when bracketed units are used. https://github.com/open-telemetry/opentelemetry-go/issues/7039.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "go.opentelemetry.io/otel/exporters/prometheus versions retracted by its author",
        "identifier": "pkg:golang/go.opentelemetry.io/otel/exporters/prometheus"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "go.opentelemetry.io/otel/exporters/prometheus v0.70.0 go.mod",
          "url": "https://proxy.golang.org/go.opentelemetry.io/otel/exporters/prometheus/@v/v0.70.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.prometheus.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/go.opentelemetry.io/otel/exporters/prometheus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v0.59.0. Source: go.opentelemetry.io/otel/exporters/prometheus v0.70.0 go.mod (https://proxy.golang.org/go.opentelemetry.io/otel/exporters/prometheus/@v/v0.70.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/go.opentelemetry.io/otel/exporters/prometheus?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/go.opentelemetry.io/otel/exporters/prometheus."
          }
        }
      ]
    }
  ]
}
</script>
