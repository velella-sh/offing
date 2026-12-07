---
title: "Unsupported actions/publish-action Node.js 16 runtime — dates, impact, migration"
description: "Versions 0.2.0 through 0.2.2 declare Node.js 16. GitHub removed that runtime from Actions runners on 2024-11-12."
layout: doc
permalink: "/rules/github-actions.publish-action.node16.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.publish-action.node16.html"
image: "/assets/og/github-actions.publish-action.node16.svg"
review_date: "2026-11-28"
last_modified_at: "2026-11-28"
json_twin: "/rules/github-actions.publish-action.node16.json"
---

# Unsupported actions/publish-action Node.js 16 runtime

**End of support** as of 2024-11-12. Replacement: actions/publish-action v0.4.0. Source: [End of life for Actions Node16](https://github.blog/changelog/2024-09-25-end-of-life-for-actions-node16/).

Check a version:

```bash
offing check pkg:github/actions/publish-action
```

Versions 0.2.0 through 0.2.2 declare Node.js 16. GitHub removed that runtime from Actions runners on 2024-11-12.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/publish-action` |
| Affected versions | `vers:semver/>=0.2.0\|<0.3.0` |
| Date from the source | 2024-11-12 |
| Replacement | actions/publish-action v0.4.0 |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-28 by codex-agent |
| Review due | 2027-11-28 (365 days after the last review) |
| Rule ID | `github-actions.publish-action.node16` |

## Sources

- [End of life for Actions Node16](https://github.blog/changelog/2024-09-25-end-of-life-for-actions-node16/) (accessed 2026-11-28)
- [actions/publish-action v0.2.0 action manifest](https://github.com/actions/publish-action/blob/v0.2.0/action.yml) (accessed 2026-11-28)
- [actions/publish-action v0.2.2 action manifest](https://github.com/actions/publish-action/blob/v0.2.2/action.yml) (accessed 2026-11-28)
- [actions/publish-action v0.3.0 action manifest](https://github.com/actions/publish-action/blob/v0.3.0/action.yml) (accessed 2026-11-28)
- [actions/publish-action v0.4.0 release](https://github.com/actions/publish-action/releases/tag/v0.4.0) (accessed 2026-11-28)
- [actions/publish-action v0.4.0 runtime manifest](https://github.com/actions/publish-action/blob/v0.4.0/action.yml) (accessed 2026-11-28)

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/publish-action Node.js 12 runtime](github-actions.publish-action.node12.html)
- [Unsupported actions/publish-action Node.js 20 runtime](github-actions.publish-action.node20.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.publish-action.node16`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.publish-action.node16.html",
      "url": "https://velella.sh/offing/rules/github-actions.publish-action.node16.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.publish-action.node16.html",
      "headline": "Unsupported actions/publish-action Node.js 16 runtime — dates, impact, migration",
      "description": "Versions 0.2.0 through 0.2.2 declare Node.js 16. GitHub removed that runtime from Actions runners on 2024-11-12.",
      "inLanguage": "en",
      "dateModified": "2026-11-28",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/publish-action Node.js 16 runtime",
        "identifier": "pkg:github/actions/publish-action"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "End of life for Actions Node16",
          "url": "https://github.blog/changelog/2024-09-25-end-of-life-for-actions-node16/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-action v0.2.0 action manifest",
          "url": "https://github.com/actions/publish-action/blob/v0.2.0/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-action v0.2.2 action manifest",
          "url": "https://github.com/actions/publish-action/blob/v0.2.2/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-action v0.3.0 action manifest",
          "url": "https://github.com/actions/publish-action/blob/v0.3.0/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-action v0.4.0 release",
          "url": "https://github.com/actions/publish-action/releases/tag/v0.4.0"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/publish-action v0.4.0 runtime manifest",
          "url": "https://github.com/actions/publish-action/blob/v0.4.0/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.publish-action.node16.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.publish-action.node16.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/publish-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2024-11-12. Affected versions: vers:semver/>=0.2.0|\u003c0.3.0. Source: End of life for Actions Node16 (https://github.blog/changelog/2024-09-25-end-of-life-for-actions-node16/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/publish-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/publish-action v0.4.0"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/publish-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/publish-action."
          }
        }
      ]
    }
  ]
}
</script>
