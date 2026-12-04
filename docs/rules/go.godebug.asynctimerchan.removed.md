---
title: "The asynctimerchan GODEBUG setting is removed — dates, impact, migration"
description: "Go 1.27 removed asynctimerchan. Timer channels created by package time now always use synchronous behavior."
layout: doc
permalink: "/rules/go.godebug.asynctimerchan.removed.html"
canonical_url: "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html"
image: "/assets/og/go.godebug.asynctimerchan.removed.svg"
review_date: "2026-12-02"
last_modified_at: "2026-12-02"
json_twin: "/rules/go.godebug.asynctimerchan.removed.json"
---

# The asynctimerchan GODEBUG setting is removed

**Removed.** The source gives no day. Replacement: Remove the setting and verify timer code with synchronous timer channels.. Source: [Go 1.27 release notes: Runtime](https://go.dev/doc/go1.27#runtime).

Check a version:

```bash
offing check pkg:generic/golang
```

Go 1.27 removed asynctimerchan. Timer channels created by package time now always use synchronous behavior.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `go` |
| Component | `pkg:generic/golang` |
| Affected versions | `vers:golang/>=1.27.0` |
| Date from the source | The source gives no day |
| Replacement | Remove the setting and verify timer code with synchronous timer channels. |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-02 by codex-agent |
| Review due | 2027-05-31 (180 days after the last review) |
| Rule ID | `go.godebug.asynctimerchan.removed` |

## Sources

- [Go 1.27 release notes: Runtime](https://go.dev/doc/go1.27#runtime) (accessed 2026-12-02)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The io/ioutil package is deprecated](go.api.io-ioutil.deprecated.html)
- [cloud.google.com/go/pubsub is deprecated](go.module.cloud.google.com.go.pubsub.deprecated.html)
- [github.com/cncf/udpa/go is deprecated](go.module.github.com.cncf.udpa.go.deprecated.html)
- [github.com/discord/lilliput is deprecated](go.module.github.com.discord.lilliput.deprecated.html)
- [github.com/golang/protobuf is deprecated](go.module.github.com.golang.protobuf.deprecated.html)
- [github.com/streadway/amqp is deprecated](go.module.github.com.streadway.amqp.deprecated.html)
- [go.opentelemetry.io/otel/exporters/zipkin is deprecated](go.module.go.opentelemetry.io.otel.exporters.zipkin.deprecated.html)
- [Go 1.20 and older are no longer supported](go.runtime.end-of-support-1.20-and-older.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.godebug.asynctimerchan.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "url": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "headline": "The asynctimerchan GODEBUG setting is removed — dates, impact, migration",
      "description": "Go 1.27 removed asynctimerchan. Timer channels created by package time now always use synchronous behavior.",
      "inLanguage": "en",
      "dateModified": "2026-12-02",
      "keywords": [
        "removed",
        "go",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The asynctimerchan GODEBUG setting is removed",
        "identifier": "pkg:generic/golang"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Go 1.27 release notes: Runtime",
          "url": "https://go.dev/doc/go1.27#runtime"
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
      "@id": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html#faq",
      "url": "https://velella.sh/offing/rules/go.godebug.asynctimerchan.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed. The source gives no day. Affected versions: vers:golang/>=1.27.0. Source: Go 1.27 release notes: Runtime (https://go.dev/doc/go1.27#runtime)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Remove the setting and verify timer code with synchronous timer channels."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/golang?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/golang."
          }
        }
      ]
    }
  ]
}
</script>
