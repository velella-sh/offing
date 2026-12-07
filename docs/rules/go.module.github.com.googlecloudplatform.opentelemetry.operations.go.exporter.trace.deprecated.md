---
title: "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace is deprecated — dates, impact, migration"
description: "The latest github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace module declares: \"Use the standard OpenTelemetry OTLP trace exporter…"
layout: doc
permalink: "/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html"
image: "/assets/og/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.json"
---

# github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace is deprecated

**Deprecated.** The source gives no day. Replacement: go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc. Source: [github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace v1.39.0 go.mod](https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/trace/@v/v1.39.0.mod).

Check a version:

```bash
offing check pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace
```

The latest github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace module declares: "Use the standard OpenTelemetry OTLP trace exporter (go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc) instead."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace` |
| Affected versions | `vers:golang/*` |
| Date from the source | The source gives no day |
| Replacement | go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated` |

## Sources

- [github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace v1.39.0 go.mod](https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/trace/@v/v1.39.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html",
      "headline": "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace is deprecated — dates, impact, migration",
      "description": "The latest github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace module declares: \"Use the standard OpenTelemetry OTLP trace exporter…",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace is deprecated",
        "identifier": "pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace v1.39.0 go.mod",
          "url": "https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/trace/@v/v1.39.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.googlecloudplatform.opentelemetry.operations.go.exporter.trace.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/*. Source: github.com/GoogleCloudPlatform/opentelemetry-operations-go/exporter/trace v1.39.0 go.mod (https://proxy.golang.org/github.com/!google!cloud!platform/opentelemetry-operations-go/exporter/trace/@v/v1.39.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/googlecloudplatform/opentelemetry-operations-go/exporter/trace."
          }
        }
      ]
    }
  ]
}
</script>
