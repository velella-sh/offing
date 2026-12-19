---
title: "go.opentelemetry.io/otel/exporters/jaeger is deprecated — dates, impact, migration"
description: "The latest go.opentelemetry.io/otel/exporters/jaeger module declares: \"This module is no longer supported. OpenTelemetry dropped support for Jaeger exporter in July 2023."
layout: doc
permalink: "/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html"
image: "/assets/og/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.json"
---

# go.opentelemetry.io/otel/exporters/jaeger is deprecated

**Deprecated.** The source gives no day. Replacement: go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracehttp or go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc. Source: [go.opentelemetry.io/otel/exporters/jaeger v1.17.0 go.mod](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/jaeger/@v/v1.17.0.mod).

Check a version:

```bash
offing check pkg:golang/go.opentelemetry.io/otel/exporters/jaeger
```

The latest go.opentelemetry.io/otel/exporters/jaeger module declares: "This module is no longer supported. OpenTelemetry dropped support for Jaeger exporter in July 2023. Jaeger officially accepts and recommends using OTLP. Use [go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracehttp] or [go.opentelemetry.io/otel/exporters/otlp/otlptrace/ot…"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/go.opentelemetry.io/otel/exporters/jaeger` |
| Affected versions | `vers:golang/*` |
| Date from the source | The source gives no day |
| Replacement | go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracehttp or go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-19 by ebb-gates@20, drafted by the `go-2` importer |
| Review due | 2027-06-17 (180 days after the last review) |
| Rule ID | `go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated` |

## Sources

- [go.opentelemetry.io/otel/exporters/jaeger v1.17.0 go.mod](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/jaeger/@v/v1.17.0.mod) (accessed 2026-12-19)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html",
      "headline": "go.opentelemetry.io/otel/exporters/jaeger is deprecated — dates, impact, migration",
      "description": "The latest go.opentelemetry.io/otel/exporters/jaeger module declares: \"This module is no longer supported. OpenTelemetry dropped support for Jaeger exporter in July 2023.",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "go.opentelemetry.io/otel/exporters/jaeger is deprecated",
        "identifier": "pkg:golang/go.opentelemetry.io/otel/exporters/jaeger"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "go.opentelemetry.io/otel/exporters/jaeger v1.17.0 go.mod",
          "url": "https://proxy.golang.org/go.opentelemetry.io/otel/exporters/jaeger/@v/v1.17.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.jaeger.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/go.opentelemetry.io/otel/exporters/jaeger?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/*. Source: go.opentelemetry.io/otel/exporters/jaeger v1.17.0 go.mod (https://proxy.golang.org/go.opentelemetry.io/otel/exporters/jaeger/@v/v1.17.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:golang/go.opentelemetry.io/otel/exporters/jaeger?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracehttp or go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/go.opentelemetry.io/otel/exporters/jaeger?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/go.opentelemetry.io/otel/exporters/jaeger."
          }
        }
      ]
    }
  ]
}
</script>
