---
title: "Unsupported actions/add-to-project Node.js 20 runtime — dates, impact, migration"
description: "The published 0.6.x and 1.x releases declare Node.js 20. GitHub removed that runtime from Actions runners on 2026-09-23."
layout: doc
permalink: "/rules/github-actions.add-to-project.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.add-to-project.node20.html"
image: "/assets/og/github-actions.add-to-project.node20.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.add-to-project.node20.json"
---

# Unsupported actions/add-to-project Node.js 20 runtime

**End of support** as of 2026-09-23. Replacement: actions/add-to-project@v2 or later. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/add-to-project
```

The published 0.6.x and 1.x releases declare Node.js 20. GitHub removed that runtime from Actions runners on 2026-09-23.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/add-to-project` |
| Affected versions | `vers:semver/>=0.6.0\|<2.0.0` |
| Date from the source | 2026-09-23 |
| Replacement | actions/add-to-project@v2 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.add-to-project.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/add-to-project v0.6.0 action manifest](https://github.com/actions/add-to-project/blob/v0.6.0/action.yml) (accessed 2026-11-15)
- [actions/add-to-project v1.0.0 action manifest](https://github.com/actions/add-to-project/blob/v1.0.0/action.yml) (accessed 2026-11-15)
- [actions/add-to-project v1.0.2 action manifest](https://github.com/actions/add-to-project/blob/v1.0.2/action.yml) (accessed 2026-11-15)
- [actions/add-to-project v2.0.0 action manifest](https://github.com/actions/add-to-project/blob/v2.0.0/action.yml) (accessed 2026-11-15)

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/add-to-project Node.js 16 runtime](github-actions.add-to-project.node16.html)

### Same ecosystem

- [Unsupported softprops/action-gh-release runtime](github-actions.action-gh-release.node20.html)
- [Unsupported actions/ai-inference runtime](github-actions.ai-inference.node20.html)
- [8398a7/action-slack is archived](github-actions.archived.8398a7.action-slack.html)
- [actions-rs/cargo is archived](github-actions.archived.actions-rs.cargo.html)
- [actions-rs/grcov is archived](github-actions.archived.actions-rs.grcov.html)
- [actions-rs/toolchain is archived](github-actions.archived.actions-rs.toolchain.html)
- [actions/create-release is archived](github-actions.archived.actions.create-release.html)
- [actions/upload-release-asset is archived](github-actions.archived.actions.upload-release-asset.html)


## Data

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.add-to-project.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.add-to-project.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.add-to-project.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.add-to-project.node20.html",
      "headline": "Unsupported actions/add-to-project Node.js 20 runtime — dates, impact, migration",
      "description": "The published 0.6.x and 1.x releases declare Node.js 20. GitHub removed that runtime from Actions runners on 2026-09-23.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/add-to-project Node.js 20 runtime",
        "identifier": "pkg:github/actions/add-to-project"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/add-to-project v0.6.0 action manifest",
          "url": "https://github.com/actions/add-to-project/blob/v0.6.0/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/add-to-project v1.0.0 action manifest",
          "url": "https://github.com/actions/add-to-project/blob/v1.0.0/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/add-to-project v1.0.2 action manifest",
          "url": "https://github.com/actions/add-to-project/blob/v1.0.2/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/add-to-project v2.0.0 action manifest",
          "url": "https://github.com/actions/add-to-project/blob/v2.0.0/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.add-to-project.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.add-to-project.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/add-to-project?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/>=0.6.0|\u003c2.0.0. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/add-to-project?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/add-to-project@v2 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/add-to-project?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/add-to-project."
          }
        }
      ]
    }
  ]
}
</script>
