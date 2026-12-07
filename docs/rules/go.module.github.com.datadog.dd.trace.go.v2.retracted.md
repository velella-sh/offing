---
title: "github.com/DataDog/dd-trace-go/v2 versions retracted by its author — dates, impact, migration"
description: "v2.12.0-dev: Tags point to a commit orphaned by an accidental squash-merge; superseded by v2.12.0-dev.1. v2.0.0-rc.1 through v2.0.0-rc.22: no rationale in go.mod."
layout: doc
permalink: "/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html"
image: "/assets/og/go.module.github.com.datadog.dd.trace.go.v2.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.json"
---

# github.com/DataDog/dd-trace-go/v2 versions retracted by its author

**Deprecated.** The source gives no day. Source: [github.com/DataDog/dd-trace-go/v2 v2.12.0 go.mod](https://proxy.golang.org/github.com/!data!dog/dd-trace-go/v2/@v/v2.12.0.mod).

Check a version:

```bash
offing check pkg:golang/github.com/datadog/dd-trace-go/v2
```

v2.12.0-dev: Tags point to a commit orphaned by an accidental squash-merge; superseded by v2.12.0-dev.1. v2.0.0-rc.1 through v2.0.0-rc.22: no rationale in go.mod. v2.0.0-beta.1 through v2.0.0-beta.11: no rationale in go.mod. v2.0.0-20240516153256-8d6fa2bea61d: no rationale in go.mod.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/datadog/dd-trace-go/v2` |
| Affected versions | `vers:golang/v2.0.0-20240516153256-8d6fa2bea61d\|>=v2.0.0-beta.1\|<=v2.0.0-beta.11\|>=v2.0.0-rc.1\|<=v2.0.0-rc.22\|v2.12.0-dev` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.datadog.dd.trace.go.v2.retracted` |

## Sources

- [github.com/DataDog/dd-trace-go/v2 v2.12.0 go.mod](https://proxy.golang.org/github.com/!data!dog/dd-trace-go/v2/@v/v2.12.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.datadog.dd.trace.go.v2.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html",
      "headline": "github.com/DataDog/dd-trace-go/v2 versions retracted by its author — dates, impact, migration",
      "description": "v2.12.0-dev: Tags point to a commit orphaned by an accidental squash-merge; superseded by v2.12.0-dev.1. v2.0.0-rc.1 through v2.0.0-rc.22: no rationale in go.mod.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/DataDog/dd-trace-go/v2 versions retracted by its author",
        "identifier": "pkg:golang/github.com/datadog/dd-trace-go/v2"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/DataDog/dd-trace-go/v2 v2.12.0 go.mod",
          "url": "https://proxy.golang.org/github.com/!data!dog/dd-trace-go/v2/@v/v2.12.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.datadog.dd.trace.go.v2.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/datadog/dd-trace-go/v2?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/v2.0.0-20240516153256-8d6fa2bea61d|>=v2.0.0-beta.1|\u003c=v2.0.0-beta.11|>=v2.0.0-rc.1|\u003c=v2.0.0-rc.22|v2.12.0-dev. Source: github.com/DataDog/dd-trace-go/v2 v2.12.0 go.mod (https://proxy.golang.org/github.com/!data!dog/dd-trace-go/v2/@v/v2.12.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/datadog/dd-trace-go/v2?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/datadog/dd-trace-go/v2."
          }
        }
      ]
    }
  ]
}
</script>
