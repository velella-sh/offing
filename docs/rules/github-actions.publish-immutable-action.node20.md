---
title: "Unsupported actions/publish-immutable-action Node.js 20 runtime — dates, impact, migration"
description: "The v0 tag and its published releases through 0.0.4 declare Node.js 20. GitHub removed that runtime from Actions runners on 2026-09-23."
layout: doc
permalink: "/rules/github-actions.publish-immutable-action.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.publish-immutable-action.node20.html"
image: "/assets/og/github-actions.publish-immutable-action.node20.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.publish-immutable-action.node20.json"
---

# Unsupported actions/publish-immutable-action Node.js 20 runtime

**End of support** as of 2026-09-23. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/publish-immutable-action
```

The v0 tag and its published releases through 0.0.4 declare Node.js 20. GitHub removed that runtime from Actions runners on 2026-09-23.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/publish-immutable-action` |
| Affected versions | `vers:semver/<=0.0.4` |
| Date from the source | 2026-09-23 |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.publish-immutable-action.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/publish-immutable-action v0 action manifest](https://github.com/actions/publish-immutable-action/blob/v0/action.yml) (accessed 2026-11-15)
- [actions/publish-immutable-action v0.0.1 action manifest](https://github.com/actions/publish-immutable-action/blob/v0.0.1/action.yml) (accessed 2026-11-15)
- [actions/publish-immutable-action v0.0.4 action manifest](https://github.com/actions/publish-immutable-action/blob/v0.0.4/action.yml) (accessed 2026-11-15)
- [actions/publish-immutable-action v0.0.4 action.yml (runs.using: node20)](https://raw.githubusercontent.com/actions/publish-immutable-action/v0.0.4/action.yml) (accessed 2026-12-06)

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Unsupported softprops/action-gh-release runtime](github-actions.action-gh-release.node20.html)
- [Unsupported actions/add-to-project Node.js 16 runtime](github-actions.add-to-project.node16.html)
- [Unsupported actions/add-to-project Node.js 20 runtime](github-actions.add-to-project.node20.html)
- [Unsupported actions/ai-inference runtime](github-actions.ai-inference.node20.html)
- [8398a7/action-slack is archived](github-actions.archived.8398a7.action-slack.html)
- [actions-rs/cargo is archived](github-actions.archived.actions-rs.cargo.html)
- [actions-rs/grcov is archived](github-actions.archived.actions-rs.grcov.html)
- [actions-rs/toolchain is archived](github-actions.archived.actions-rs.toolchain.html)


## Data

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.publish-immutable-action.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.publish-immutable-action.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.publish-immutable-action.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.publish-immutable-action.node20.html",
      "headline": "Unsupported actions/publish-immutable-action Node.js 20 runtime — dates, impact, migration",
      "description": "The v0 tag and its published releases through 0.0.4 declare Node.js 20. GitHub removed that runtime from Actions runners on 2026-09-23.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/publish-immutable-action Node.js 20 runtime",
        "identifier": "pkg:github/actions/publish-immutable-action"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-immutable-action v0 action manifest",
          "url": "https://github.com/actions/publish-immutable-action/blob/v0/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-immutable-action v0.0.1 action manifest",
          "url": "https://github.com/actions/publish-immutable-action/blob/v0.0.1/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-immutable-action v0.0.4 action manifest",
          "url": "https://github.com/actions/publish-immutable-action/blob/v0.0.4/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-immutable-action v0.0.4 action.yml (runs.using: node20)",
          "url": "https://raw.githubusercontent.com/actions/publish-immutable-action/v0.0.4/action.yml"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/github-actions.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/github-actions.publish-immutable-action.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.publish-immutable-action.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/publish-immutable-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/\u003c=0.0.4. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/publish-immutable-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/publish-immutable-action."
          }
        }
      ]
    }
  ]
}
</script>
