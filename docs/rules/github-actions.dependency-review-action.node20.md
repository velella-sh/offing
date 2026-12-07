---
title: "Unsupported actions/dependency-review-action runtime (>=4.0.0|<5.0.0) — dates, impact, migration"
description: "v4 sets runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v5 sets runs.using to node24."
layout: doc
permalink: "/rules/github-actions.dependency-review-action.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.dependency-review-action.node20.html"
image: "/assets/og/github-actions.dependency-review-action.node20.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.dependency-review-action.node20.json"
---

# Unsupported actions/dependency-review-action runtime

**End of support** as of 2026-09-23. Replacement: actions/dependency-review-action@v5 or later. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/dependency-review-action
```

v4 sets runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v5 sets runs.using to node24.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/dependency-review-action` |
| Affected versions | `vers:semver/>=4.0.0\|<5.0.0` |
| Date from the source | 2026-09-23 |
| Replacement | actions/dependency-review-action@v5 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.dependency-review-action.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/dependency-review-action v4 action.yml](https://github.com/actions/dependency-review-action/blob/v4/action.yml) (accessed 2026-11-15)
- [actions/dependency-review-action v5 action.yml](https://github.com/actions/dependency-review-action/blob/v5/action.yml) (accessed 2026-11-15)

## Migration

**Constraints**

- Keep fail-on-severity, the license and package lists, and repo-token. The v4 and v5 action.yml files declare the same input names; v5 sets runs.using to node24.

**Steps**

1. **Upgrade dependency-review-action.** Change the uses reference to actions/dependency-review-action@v5 or a later major. v4 still sets runs.using to node20.
2. **Review dependency policy inputs.** Keep fail-on-severity, license allow and deny lists, and deny-packages aligned with the v5 action.yml.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/dependency-review-action runtime](github-actions.dependency-review-action.node16.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.dependency-review-action.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.dependency-review-action.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.dependency-review-action.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.dependency-review-action.node20.html",
      "headline": "Unsupported actions/dependency-review-action runtime (>=4.0.0|\u003c5.0.0) — dates, impact, migration",
      "description": "v4 sets runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v5 sets runs.using to node24.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/dependency-review-action runtime",
        "identifier": "pkg:github/actions/dependency-review-action"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/dependency-review-action v4 action.yml",
          "url": "https://github.com/actions/dependency-review-action/blob/v4/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/dependency-review-action v5 action.yml",
          "url": "https://github.com/actions/dependency-review-action/blob/v5/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.dependency-review-action.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.dependency-review-action.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/dependency-review-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/>=4.0.0|\u003c5.0.0. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/dependency-review-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/dependency-review-action@v5 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/dependency-review-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/dependency-review-action."
          }
        }
      ]
    }
  ]
}
</script>
