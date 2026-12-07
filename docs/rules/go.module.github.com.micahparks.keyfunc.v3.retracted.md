---
title: "github.com/MicahParks/keyfunc/v3 versions retracted by its author — dates, impact, migration"
description: "v3.3.6 through v3.3.7: Potential race condition in refresh goroutine: https://github.com/MicahParks/jwkset/pull/42. v3.3.0: Incorrect return type in keyfunc.Keyfunc interface."
layout: doc
permalink: "/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html"
image: "/assets/og/go.module.github.com.micahparks.keyfunc.v3.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.json"
---

# github.com/MicahParks/keyfunc/v3 versions retracted by its author

**Deprecated.** The source gives no day. Source: [github.com/MicahParks/keyfunc/v3 v3.9.2 go.mod](https://proxy.golang.org/github.com/!micah!parks/keyfunc/v3/@v/v3.9.2.mod).

Check a version:

```bash
offing check pkg:golang/github.com/micahparks/keyfunc/v3
```

v3.3.6 through v3.3.7: Potential race condition in refresh goroutine: https://github.com/MicahParks/jwkset/pull/42. v3.3.0: Incorrect return type in keyfunc.Keyfunc interface. v3.0.0 through v3.3.5: HTTP client only overwrites and appends JWK to local cache during refresh: https://github.com/MicahParks/jwkset/issues/40.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/micahparks/keyfunc/v3` |
| Affected versions | `vers:golang/>=v3.0.0\|<=v3.3.5\|>=v3.3.6\|<=v3.3.7` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.micahparks.keyfunc.v3.retracted` |

## Sources

- [github.com/MicahParks/keyfunc/v3 v3.9.2 go.mod](https://proxy.golang.org/github.com/!micah!parks/keyfunc/v3/@v/v3.9.2.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.micahparks.keyfunc.v3.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html",
      "headline": "github.com/MicahParks/keyfunc/v3 versions retracted by its author — dates, impact, migration",
      "description": "v3.3.6 through v3.3.7: Potential race condition in refresh goroutine: https://github.com/MicahParks/jwkset/pull/42. v3.3.0: Incorrect return type in keyfunc.Keyfunc interface.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/MicahParks/keyfunc/v3 versions retracted by its author",
        "identifier": "pkg:golang/github.com/micahparks/keyfunc/v3"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/MicahParks/keyfunc/v3 v3.9.2 go.mod",
          "url": "https://proxy.golang.org/github.com/!micah!parks/keyfunc/v3/@v/v3.9.2.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.micahparks.keyfunc.v3.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/micahparks/keyfunc/v3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v3.0.0|\u003c=v3.3.5|>=v3.3.6|\u003c=v3.3.7. Source: github.com/MicahParks/keyfunc/v3 v3.9.2 go.mod (https://proxy.golang.org/github.com/!micah!parks/keyfunc/v3/@v/v3.9.2.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/micahparks/keyfunc/v3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/micahparks/keyfunc/v3."
          }
        }
      ]
    }
  ]
}
</script>
