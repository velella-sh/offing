---
title: "go.opentelemetry.io/otel/exporters/zipkin is deprecated — dates, impact, migration"
description: "The latest go.opentelemetry.io/otel/exporters/zipkin module declares: \"The zipkin exporter is deprecated and will be removed in early 2027."
layout: doc
permalink: "/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html"
image: "/assets/og/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.json"
---

# go.opentelemetry.io/otel/exporters/zipkin is deprecated

**Deprecated** as of 2026-02-02. Source: [go.opentelemetry.io/otel/exporters/zipkin v1.47.0 go.mod](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/zipkin/@v/v1.47.0.mod).

Check a version:

```bash
offing check pkg:golang/go.opentelemetry.io/otel/exporters/zipkin
```

The latest go.opentelemetry.io/otel/exporters/zipkin module declares: "The zipkin exporter is deprecated and will be removed in early 2027. See the blog post "Deprecating Zipkin Exporter": https://opentelemetry.io/blog/2025/deprecating-zipkin-exporters/"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/go.opentelemetry.io/otel/exporters/zipkin` |
| Affected versions | `vers:golang/*` |
| Date from the source | 2026-02-02 |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated` |

## Sources

- [go.opentelemetry.io/otel/exporters/zipkin v1.47.0 go.mod](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/zipkin/@v/v1.47.0.mod) (accessed 2026-12-06)
- [Go module deprecation reference](https://go.dev/ref/mod#go-mod-file-module-deprecation) (accessed 2026-10-20)
- [OpenTelemetry Go v1.40.0](https://github.com/open-telemetry/opentelemetry-go/releases/tag/v1.40.0) (accessed 2026-12-05)
- [Zipkin exporter v1.40.0 module metadata](https://proxy.golang.org/go.opentelemetry.io/otel/exporters/zipkin/@v/v1.40.0.mod) (accessed 2026-12-05)
- [OpenTelemetry blog: Deprecating Zipkin Exporter](https://opentelemetry.io/blog/2025/deprecating-zipkin-exporters/) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep go.mod and go.sum consistent: after the change no package should still require go.opentelemetry.io/otel/exporters/zipkin, directly or through a replace directive.
- go.opentelemetry.io/otel/exporters/zipkin names no replacement module; pick a maintained alternative or accept the risk, and record the decision.

**Steps**

1. **Replace the deprecated module.** Replace the go.opentelemetry.io/otel/exporters/zipkin requirement with a maintained alternative that fits how the project uses it, then run `go mod tidy`.
2. **Migrate imports and calls.** Update imports and calls of go.opentelemetry.io/otel/exporters/zipkin in the reported files to the chosen alternative.

**Verification**

- `go build ./... && go test ./...`: Build and test every package without the deprecated module.
- `go mod tidy && git diff --exit-code go.mod go.sum`: Confirm go.mod and go.sum are tidy after the replacement.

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html",
      "headline": "go.opentelemetry.io/otel/exporters/zipkin is deprecated — dates, impact, migration",
      "description": "The latest go.opentelemetry.io/otel/exporters/zipkin module declares: \"The zipkin exporter is deprecated and will be removed in early 2027.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "go.opentelemetry.io/otel/exporters/zipkin is deprecated",
        "identifier": "pkg:golang/go.opentelemetry.io/otel/exporters/zipkin"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "go.opentelemetry.io/otel/exporters/zipkin v1.47.0 go.mod",
          "url": "https://proxy.golang.org/go.opentelemetry.io/otel/exporters/zipkin/@v/v1.47.0.mod"
        },
        {
          "@type": "CreativeWork",
          "name": "Go module deprecation reference",
          "url": "https://go.dev/ref/mod#go-mod-file-module-deprecation"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenTelemetry Go v1.40.0",
          "url": "https://github.com/open-telemetry/opentelemetry-go/releases/tag/v1.40.0"
        },
        {
          "@type": "CreativeWork",
          "name": "Zipkin exporter v1.40.0 module metadata",
          "url": "https://proxy.golang.org/go.opentelemetry.io/otel/exporters/zipkin/@v/v1.40.0.mod"
        },
        {
          "@type": "CreativeWork",
          "name": "OpenTelemetry blog: Deprecating Zipkin Exporter",
          "url": "https://opentelemetry.io/blog/2025/deprecating-zipkin-exporters/"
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
      "@id": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/go.opentelemetry.io/otel/exporters/zipkin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-02-02. Affected versions: vers:golang/*. Source: go.opentelemetry.io/otel/exporters/zipkin v1.47.0 go.mod (https://proxy.golang.org/go.opentelemetry.io/otel/exporters/zipkin/@v/v1.47.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/go.opentelemetry.io/otel/exporters/zipkin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/go.opentelemetry.io/otel/exporters/zipkin."
          }
        }
      ]
    }
  ]
}
</script>
