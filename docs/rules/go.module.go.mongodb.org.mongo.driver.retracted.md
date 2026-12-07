---
title: "go.mongodb.org/mongo-driver versions retracted by its author — dates, impact, migration"
description: "v1.13.0: GODRIVER-3059: The v1.13.0 Git tag changed, causing security errors when users downloaded the Go driver module."
layout: doc
permalink: "/rules/go.module.go.mongodb.org.mongo.driver.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.go.mongodb.org.mongo.driver.retracted.html"
image: "/assets/og/go.module.go.mongodb.org.mongo.driver.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.go.mongodb.org.mongo.driver.retracted.json"
---

# go.mongodb.org/mongo-driver versions retracted by its author

**Deprecated.** The source gives no day. Source: [go.mongodb.org/mongo-driver v1.17.10 go.mod](https://proxy.golang.org/go.mongodb.org/mongo-driver/@v/v1.17.10.mod).

Check a version:

```bash
offing check pkg:golang/go.mongodb.org/mongo-driver
```

v1.13.0: GODRIVER-3059: The v1.13.0 Git tag changed, causing security errors when users downloaded the Go driver module. Also, the BSON performance improvements introduced a panic when marshaling/unmarshaling Go errors.. v1.11.8: Contains minor changes meant for v1.12.1.. v1.11.5: Contains import failure.. v1.11.0 through v1.11.2: Retract v1.11.0 through v1.11.2 because they contain a data race bug in operation memory pooling that may cause undefined behavior when reading raw BSON responses in error documents. Resolved by GODRIVER-2677.. v1.10.0: Contains a possible data corruption bug in RewrapManyDataKey when using libmongocrypt versions less than 1.5.2.. v1.7.0 through v1.7.1: Contains data race bug in background connection establishment.. v1.6.0 through v1.6.1: Contains data race bug in background connection establishment..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/go.mongodb.org/mongo-driver` |
| Affected versions | `vers:golang/>=v1.6.0\|<=v1.6.1\|>=v1.7.0\|<=v1.7.1\|v1.10.0\|>=v1.11.0\|<=v1.11.2\|v1.11.5\|v1.11.8\|v1.13.0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.go.mongodb.org.mongo.driver.retracted` |

## Sources

- [go.mongodb.org/mongo-driver v1.17.10 go.mod](https://proxy.golang.org/go.mongodb.org/mongo-driver/@v/v1.17.10.mod) (accessed 2026-12-05)

## Detected by

The [`go`](../detectors/go.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [go.mongodb.org/mongo-driver is deprecated](go.module.go.mongodb.org.mongo.driver.deprecated.html)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.go.mongodb.org.mongo.driver.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.go.mongodb.org.mongo.driver.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.go.mongodb.org.mongo.driver.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.go.mongodb.org.mongo.driver.retracted.html",
      "headline": "go.mongodb.org/mongo-driver versions retracted by its author — dates, impact, migration",
      "description": "v1.13.0: GODRIVER-3059: The v1.13.0 Git tag changed, causing security errors when users downloaded the Go driver module.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "go.mongodb.org/mongo-driver versions retracted by its author",
        "identifier": "pkg:golang/go.mongodb.org/mongo-driver"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "go.mongodb.org/mongo-driver v1.17.10 go.mod",
          "url": "https://proxy.golang.org/go.mongodb.org/mongo-driver/@v/v1.17.10.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.go.mongodb.org.mongo.driver.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.go.mongodb.org.mongo.driver.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/go.mongodb.org/mongo-driver?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v1.6.0|\u003c=v1.6.1|>=v1.7.0|\u003c=v1.7.1|v1.10.0|>=v1.11.0|\u003c=v1.11.2|v1.11.5|v1.11.8|v1.13.0. Source: go.mongodb.org/mongo-driver v1.17.10 go.mod (https://proxy.golang.org/go.mongodb.org/mongo-driver/@v/v1.17.10.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/go.mongodb.org/mongo-driver?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/go.mongodb.org/mongo-driver."
          }
        }
      ]
    }
  ]
}
</script>
