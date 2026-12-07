---
title: "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric is deprecated — dates, impact, migration"
description: "The latest github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric module declares: \"Use the standard OpenTelemetry OTLP metric exporter…"
layout: doc
permalink: "/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html"
image: "/assets/og/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.json"
---

# github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric is deprecated

**Deprecated.** The source gives no day. Replacement: go.opentelemetry.io/otel/exporters/otlp/otlpmetric/otlpmetricgrpc. Source: [github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric v0.63.0 go.mod](https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/metric/@v/v0.63.0.mod).

Check a version:

```bash
offing check pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric
```

The latest github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric module declares: "Use the standard OpenTelemetry OTLP metric exporter (go.opentelemetry.io/otel/exporters/otlp/otlpmetric/otlpmetricgrpc) instead."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric` |
| Affected versions | `vers:golang/*` |
| Date from the source | The source gives no day |
| Replacement | go.opentelemetry.io/otel/exporters/otlp/otlpmetric/otlpmetricgrpc |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated` |

## Sources

- [github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric v0.63.0 go.mod](https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/metric/@v/v0.63.0.mod) (accessed 2026-12-05)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric versions retracted by its author](go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.retracted.html)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html",
      "headline": "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric is deprecated — dates, impact, migration",
      "description": "The latest github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric module declares: \"Use the standard OpenTelemetry OTLP metric exporter…",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric is deprecated",
        "identifier": "pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric v0.63.0 go.mod",
          "url": "https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/metric/@v/v0.63.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.metric.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/*. Source: github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric v0.63.0 go.mod (https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/metric/@v/v0.63.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "go.opentelemetry.io/otel/exporters/otlp/otlpmetric/otlpmetricgrpc"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/metric."
          }
        }
      ]
    }
  ]
}
</script>
