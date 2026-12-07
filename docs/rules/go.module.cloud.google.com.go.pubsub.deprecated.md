---
title: "cloud.google.com/go/pubsub is deprecated — dates, impact, migration"
description: "The latest cloud.google.com/go/pubsub module declares: \"use cloud.google.com/go/pubsub/v2 instead. This version will be supported with bug fixes and security patches until December 31st, 2026."
layout: doc
permalink: "/rules/go.module.cloud.google.com.go.pubsub.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/go.module.cloud.google.com.go.pubsub.deprecated.html"
image: "/assets/og/go.module.cloud.google.com.go.pubsub.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/go.module.cloud.google.com.go.pubsub.deprecated.json"
---

# cloud.google.com/go/pubsub is deprecated

**Deprecated** as of 2026-03-31. Replacement: cloud.google.com/go/pubsub/v2. Source: [cloud.google.com/go/pubsub v1.51.1 go.mod](https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.51.1.mod).

Check a version:

```bash
offing check pkg:golang/cloud.google.com/go/pubsub
```

The latest cloud.google.com/go/pubsub module declares: "use cloud.google.com/go/pubsub/v2 instead. This version will be supported with bug fixes and security patches until December 31st, 2026. For migration, see https://github.com/googleapis/google-cloud-go/blob/main/pubsub/MIGRATING.md"

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/cloud.google.com/go/pubsub` |
| Affected versions | `vers:golang/*` |
| Date from the source | 2026-03-31 |
| Replacement | cloud.google.com/go/pubsub/v2 |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `go.module.cloud.google.com.go.pubsub.deprecated` |

## Sources

- [cloud.google.com/go/pubsub v1.51.1 go.mod](https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.51.1.mod) (accessed 2026-12-06)
- [Go module deprecation reference](https://go.dev/ref/mod#go-mod-file-module-deprecation) (accessed 2026-10-20)
- [cloud.google.com/go/pubsub v1.50.2 go.mod (first release with the Deprecated directive)](https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.50.2.mod) (accessed 2026-12-06)
- [cloud.google.com/go/pubsub v1.50.2 release info](https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.50.2.info) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep go.mod and go.sum consistent: after the change no package should still require cloud.google.com/go/pubsub, directly or through a replace directive.
- Check cloud.google.com/go/pubsub/v2 for API differences before switching; it may not be a drop-in replacement for every cloud.google.com/go/pubsub call.

**Steps**

1. **Replace the deprecated module.** Replace the cloud.google.com/go/pubsub requirement with cloud.google.com/go/pubsub/v2 (`go get cloud.google.com/go/pubsub/v2@latest`), then run `go mod tidy`.
2. **Migrate imports and calls.** Update imports and calls of cloud.google.com/go/pubsub in the reported files to cloud.google.com/go/pubsub/v2.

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
- [cloud.google.com/go/spanner versions retracted by its author](go.module.cloud.google.com.go.spanner.retracted.html)
- [cloud.google.com/go/storage versions retracted by its author](go.module.cloud.google.com.go.storage.retracted.html)
- [connectrpc.com/connect versions retracted by its author](go.module.connectrpc.com.connect.retracted.html)
- [connectrpc.com/grpchealth versions retracted by its author](go.module.connectrpc.com.grpchealth.retracted.html)


## Data

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.cloud.google.com.go.pubsub.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.pubsub.deprecated.html",
      "url": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.pubsub.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.pubsub.deprecated.html",
      "headline": "cloud.google.com/go/pubsub is deprecated — dates, impact, migration",
      "description": "The latest cloud.google.com/go/pubsub module declares: \"use cloud.google.com/go/pubsub/v2 instead. This version will be supported with bug fixes and security patches until December 31st, 2026.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "cloud.google.com/go/pubsub is deprecated",
        "identifier": "pkg:golang/cloud.google.com/go/pubsub"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "cloud.google.com/go/pubsub v1.51.1 go.mod",
          "url": "https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.51.1.mod"
        },
        {
          "@type": "CreativeWork",
          "name": "Go module deprecation reference",
          "url": "https://go.dev/ref/mod#go-mod-file-module-deprecation"
        },
        {
          "@type": "CreativeWork",
          "name": "cloud.google.com/go/pubsub v1.50.2 go.mod (first release with the Deprecated directive)",
          "url": "https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.50.2.mod"
        },
        {
          "@type": "CreativeWork",
          "name": "cloud.google.com/go/pubsub v1.50.2 release info",
          "url": "https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.50.2.info"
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
      "@id": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.pubsub.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.cloud.google.com.go.pubsub.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/cloud.google.com/go/pubsub?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-03-31. Affected versions: vers:golang/*. Source: cloud.google.com/go/pubsub v1.51.1 go.mod (https://proxy.golang.org/cloud.google.com/go/pubsub/@v/v1.51.1.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:golang/cloud.google.com/go/pubsub?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "cloud.google.com/go/pubsub/v2"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/cloud.google.com/go/pubsub?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/cloud.google.com/go/pubsub."
          }
        }
      ]
    }
  ]
}
</script>
