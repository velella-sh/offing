---
title: "github.com/open-policy-agent/opa versions retracted by its author — dates, impact, migration"
description: "v0.1.0-rc1 through v0.14.2: Use the path github.com/open-policy-agent/opa (lower-case), not github.com/open-policy-agent/OPA."
layout: doc
permalink: "/rules/go.module.github.com.open.policy.agent.opa.retracted.html"
canonical_url: "https://velella.sh/offing/rules/go.module.github.com.open.policy.agent.opa.retracted.html"
image: "/assets/og/go.module.github.com.open.policy.agent.opa.retracted.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/go.module.github.com.open.policy.agent.opa.retracted.json"
---

# github.com/open-policy-agent/opa versions retracted by its author

**Deprecated.** The source gives no day. Source: [github.com/open-policy-agent/opa v1.23.0 go.mod](https://proxy.golang.org/github.com/open-policy-agent/opa/@v/v1.23.0.mod).

Check a version:

```bash
offing check pkg:golang/github.com/open-policy-agent/opa
```

v0.1.0-rc1 through v0.14.2: Use the path github.com/open-policy-agent/opa (lower-case), not github.com/open-policy-agent/OPA. Before 0.15.0 OPA was not using go modules and the correct import path was not enforced..

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `go` |
| Component | `pkg:golang/github.com/open-policy-agent/opa` |
| Affected versions | `vers:golang/>=v0.1.0-rc1\|<=v0.14.2` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `go-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `go.module.github.com.open.policy.agent.opa.retracted` |

## Sources

- [github.com/open-policy-agent/opa v1.23.0 go.mod](https://proxy.golang.org/github.com/open-policy-agent/opa/@v/v1.23.0.mod) (accessed 2026-12-05)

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

This page is generated from [`registry/go.json`](https://github.com/velella-sh/offing/blob/main/registry/go.json), rule `go.module.github.com.open.policy.agent.opa.retracted`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/go.module.github.com.open.policy.agent.opa.retracted.html",
      "url": "https://velella.sh/offing/rules/go.module.github.com.open.policy.agent.opa.retracted.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/go.module.github.com.open.policy.agent.opa.retracted.html",
      "headline": "github.com/open-policy-agent/opa versions retracted by its author — dates, impact, migration",
      "description": "v0.1.0-rc1 through v0.14.2: Use the path github.com/open-policy-agent/opa (lower-case), not github.com/open-policy-agent/OPA.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "go",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "github.com/open-policy-agent/opa versions retracted by its author",
        "identifier": "pkg:golang/github.com/open-policy-agent/opa"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "github.com/open-policy-agent/opa v1.23.0 go.mod",
          "url": "https://proxy.golang.org/github.com/open-policy-agent/opa/@v/v1.23.0.mod"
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
      "@id": "https://velella.sh/offing/rules/go.module.github.com.open.policy.agent.opa.retracted.html#faq",
      "url": "https://velella.sh/offing/rules/go.module.github.com.open.policy.agent.opa.retracted.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:golang/github.com/open-policy-agent/opa?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:golang/>=v0.1.0-rc1|\u003c=v0.14.2. Source: github.com/open-policy-agent/opa v1.23.0 go.mod (https://proxy.golang.org/github.com/open-policy-agent/opa/@v/v1.23.0.mod)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:golang/github.com/open-policy-agent/opa?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:golang/github.com/open-policy-agent/opa."
          }
        }
      ]
    }
  ]
}
</script>
