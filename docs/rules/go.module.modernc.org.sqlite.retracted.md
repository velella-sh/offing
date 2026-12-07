---
title: "modernc.org/sqlite versions retracted by its author — dates, impact, migration"
description: "v1.16.0 through v1.17.2: https://gitlab.com/cznic/sqlite/-/issues/100. v1.19.0: module source tree too large (max size is 524288000 bytes). v1.20.1: https://gitlab.com/cznic/sqlite/-/issues/123."
layout: doc
permalink: "/rules/go.module.modernc.org.sqlite.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.modernc.org.sqlite.retracted.html"
image: "/assets/og/go.module.modernc.org.sqlite.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.modernc.org.sqlite.retracted.json"
---

# modernc.org/sqlite versions retracted by its author

**Deprecated.** The source gives no day. Source: [modernc.org/sqlite v1.64.0 go.mod](https://proxy.golang.org/modernc.org/sqlite/@v/v1.64.0.mod).

Check a version:

```bash
offing check pkg:golang/modernc.org/sqlite
```

v1.16.0 through v1.17.2: https://gitlab.com/cznic/sqlite/-/issues/100. v1.19.0: module source tree too large (max size is 524288000 bytes). v1.20.1: https://gitlab.com/cznic/sqlite/-/issues/123. v1.29.4: tagged accidentally w/o builders checking the commit. v1.33.0: intended to resolve #177 but breaks clients. v1.34.3: intended to resolve #199 but breaks clients, see #200, fix in 1fcc86e9. v1.42.0: Accidentaly broken, reverting to v1.41.0 state.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/modernc.org/sqlite` |
| Affected versions | `vers:golang/>=v1.16.0\|<=v1.17.2\|v1.19.0\|v1.20.1\|v1.29.4\|v1.33.0\|v1.34.3\|v1.42.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.modernc.org.sqlite.retracted` |

## Sources

- [modernc.org/sqlite v1.64.0 go.mod](https://proxy.golang.org/modernc.org/sqlite/@v/v1.64.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.modernc.org.sqlite.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.modernc.org.sqlite.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.modernc.org.sqlite.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.modernc.org.sqlite.retracted.html",
      "headline": "modernc.org/sqlite versions retracted by its author — dates, impact, migration",
      "description": "v1.16.0 through v1.17.2: https://gitlab.com/cznic/sqlite/-/issues/100. v1.19.0: module source tree too large (max size is 524288000 bytes). v1.20.1: https://gitlab.com/cznic/sqlite/-/issues/123.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "modernc.org/sqlite versions retracted by its author",
        "identifier": "pkg:golang/modernc.org/sqlite"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "modernc.org/sqlite v1.64.0 go.mod",
          "url": "https://proxy.golang.org/modernc.org/sqlite/@v/v1.64.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.modernc.org.sqlite.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.modernc.org.sqlite.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/modernc.org/sqlite?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v1.16.0|\u003c=v1.17.2|v1.19.0|v1.20.1|v1.29.4|v1.33.0|v1.34.3|v1.42.0. Source: modernc.org/sqlite v1.64.0 go.mod (https://proxy.golang.org/modernc.org/sqlite/@v/v1.64.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/modernc.org/sqlite?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/modernc.org/sqlite."
          }
        }
      ]
    }
  ]
}
</script>
