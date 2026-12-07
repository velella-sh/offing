---
title: "Unsupported actions/download-artifact runtime — dates, impact, migration"
description: "v4, v5, and v6 set runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v7 sets runs.using to node24."
layout: doc
permalink: "/rules/github-actions.download-artifact.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.download-artifact.node20.html"
image: "/assets/og/github-actions.download-artifact.node20.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.download-artifact.node20.json"
---

# Unsupported actions/download-artifact runtime

**End of support** as of 2026-09-23. Replacement: actions/download-artifact@v7 or later. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/download-artifact
```

v4, v5, and v6 set runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v7 sets runs.using to node24.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/download-artifact` |
| Affected versions | `vers:semver/>=4.0.0\|<7.0.0` |
| Date from the source | 2026-09-23 |
| Replacement | actions/download-artifact@v7 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.download-artifact.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/download-artifact v6 action.yml](https://github.com/actions/download-artifact/blob/v6/action.yml) (accessed 2026-11-15)
- [actions/download-artifact v7 action.yml](https://github.com/actions/download-artifact/blob/v7/action.yml) (accessed 2026-11-15)

## Migration

**Constraints**

- Preserve artifact selection, download paths, merge behavior, and downstream file locations.

**Steps**

1. **Upgrade download-artifact.** Change the uses reference to actions/download-artifact@v7 or a later release. v4, v5, and v6 still run on Node.js 20.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Retired actions/download-artifact release](github-actions.download-artifact.retired.html)
- [Removed actions/download-artifact v1 and v2](github-actions.download-artifact.v1-v2.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.download-artifact.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.download-artifact.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.download-artifact.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.download-artifact.node20.html",
      "headline": "Unsupported actions/download-artifact runtime — dates, impact, migration",
      "description": "v4, v5, and v6 set runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v7 sets runs.using to node24.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/download-artifact runtime",
        "identifier": "pkg:github/actions/download-artifact"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/download-artifact v6 action.yml",
          "url": "https://github.com/actions/download-artifact/blob/v6/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/download-artifact v7 action.yml",
          "url": "https://github.com/actions/download-artifact/blob/v7/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.download-artifact.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.download-artifact.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/download-artifact?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/>=4.0.0|\u003c7.0.0. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/download-artifact?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/download-artifact@v7 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/download-artifact?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/download-artifact."
          }
        }
      ]
    }
  ]
}
</script>
