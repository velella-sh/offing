---
title: "github.com/streadway/amqp is deprecated — dates, impact, migration"
description: "The latest github.com/streadway/amqp module declares: \"Consider using the github.com/rabbitmq/amqp091-go package instead.\""
layout: doc
permalink: "/rules/go.module.github.com.streadway.amqp.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.streadway.amqp.deprecated.html"
image: "/assets/og/go.module.github.com.streadway.amqp.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/go.module.github.com.streadway.amqp.deprecated.json"
---

# github.com/streadway/amqp is deprecated

**Deprecated** as of 2023-06-19. Replacement: github.com/rabbitmq/amqp091-go. Source: [github.com/streadway/amqp v1.1.0 go.mod](https://proxy.golang.org/github.com/streadway/amqp/@v/v1.1.0.mod).

Check a version:

```bash
offing check pkg:golang/github.com/streadway/amqp
```

The latest github.com/streadway/amqp module declares: "Consider using the github.com/rabbitmq/amqp091-go package instead."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/streadway/amqp` |
| Affected versions | `vers:golang/*` |
| Date from the source | 2023-06-19 |
| Replacement | github.com/rabbitmq/amqp091-go |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `go.module.github.com.streadway.amqp.deprecated` |

## Sources

- [github.com/streadway/amqp v1.1.0 go.mod](https://proxy.golang.org/github.com/streadway/amqp/@v/v1.1.0.mod) (accessed 2026-12-06)
- [Go module deprecation reference](https://go.dev/ref/mod#go-mod-file-module-deprecation) (accessed 2026-10-20)
- [github.com/streadway/amqp v1.1.0 release info](https://proxy.golang.org/github.com/streadway/amqp/@v/v1.1.0.info) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep go.mod and go.sum consistent: after the change no package should still require github.com/streadway/amqp, directly or through a replace directive.
- Check github.com/rabbitmq/amqp091-go for API differences before switching; it may not be a drop-in replacement for every github.com/streadway/amqp call.

**Steps**

1. **Replace the deprecated module.** Replace the github.com/streadway/amqp requirement with github.com/rabbitmq/amqp091-go (`go get github.com/rabbitmq/amqp091-go@latest`), then run `go mod tidy`.
2. **Migrate imports and calls.** Update imports and calls of github.com/streadway/amqp in the reported files to github.com/rabbitmq/amqp091-go.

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.streadway.amqp.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.streadway.amqp.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.streadway.amqp.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.streadway.amqp.deprecated.html",
      "headline": "github.com/streadway/amqp is deprecated — dates, impact, migration",
      "description": "The latest github.com/streadway/amqp module declares: \"Consider using the github.com/rabbitmq/amqp091-go package instead.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/streadway/amqp is deprecated",
        "identifier": "pkg:golang/github.com/streadway/amqp"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/streadway/amqp v1.1.0 go.mod",
          "url": "https://proxy.golang.org/github.com/streadway/amqp/@v/v1.1.0.mod"
        },
        {
          "@type": "CreativeWork",
          "name": "Go module deprecation reference",
          "url": "https://go.dev/ref/mod#go-mod-file-module-deprecation"
        },
        {
          "@type": "CreativeWork",
          "name": "github.com/streadway/amqp v1.1.0 release info",
          "url": "https://proxy.golang.org/github.com/streadway/amqp/@v/v1.1.0.info"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.streadway.amqp.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.streadway.amqp.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/streadway/amqp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2023-06-19. Affected versions: vers:golang/*. Source: github.com/streadway/amqp v1.1.0 go.mod (https://proxy.golang.org/github.com/streadway/amqp/@v/v1.1.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:golang/github.com/streadway/amqp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "github.com/rabbitmq/amqp091-go"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/streadway/amqp?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/streadway/amqp."
          }
        }
      ]
    }
  ]
}
</script>
