---
title: "Unsupported actions/go-dependency-submission runtime (>=2.0.0|<3.0.0) — dates, impact, migration"
description: "v2 sets runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. The default branch sets runs.using to node24 and is not tagged as a major."
layout: doc
permalink: "/rules/github-actions.go-dependency-submission.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.go-dependency-submission.node20.html"
image: "/assets/og/github-actions.go-dependency-submission.node20.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.go-dependency-submission.node20.json"
---

# Unsupported actions/go-dependency-submission runtime

**End of support** as of 2026-09-23. Replacement: A published actions/go-dependency-submission release whose action.yml sets runs.using to node24. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/go-dependency-submission
```

v2 sets runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. The default branch sets runs.using to node24 and is not tagged as a major.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/go-dependency-submission` |
| Affected versions | `vers:semver/>=2.0.0\|<3.0.0` |
| Date from the source | 2026-09-23 |
| Replacement | A published actions/go-dependency-submission release whose action.yml sets runs.using to node24 |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.go-dependency-submission.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/go-dependency-submission v2 action.yml](https://github.com/actions/go-dependency-submission/blob/v2/action.yml) (accessed 2026-11-15)
- [actions/go-dependency-submission main action.yml](https://github.com/actions/go-dependency-submission/blob/main/action.yml) (accessed 2026-11-15)
- [actions/go-dependency-submission v2.0.3 action.yml (runs.using: node20)](https://raw.githubusercontent.com/actions/go-dependency-submission/v2.0.3/action.yml) (accessed 2026-12-06)

## Migration

**Constraints**

- v1 sets runs.using to node16 and v2 sets it to node20. The default branch sets runs.using to node24 and adds snapshot-sha, snapshot-ref, detector-name, detector-version, and detector-url. That branch is not tagged as a major.

**Steps**

1. **Move to a Node.js 24 release.** Do not stay on v2. Keep token, go-mod-path, and go-build-target, and review the snapshot and detector inputs on the default branch when a major that sets runs.using to node24 is published.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/go-dependency-submission runtime](github-actions.go-dependency-submission.node16.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.go-dependency-submission.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.go-dependency-submission.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.go-dependency-submission.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.go-dependency-submission.node20.html",
      "headline": "Unsupported actions/go-dependency-submission runtime (>=2.0.0|\u003c3.0.0) — dates, impact, migration",
      "description": "v2 sets runs.using to node20. GitHub removed Node.js 20 from Actions runners on 2026-09-23. The default branch sets runs.using to node24 and is not tagged as a major.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/go-dependency-submission runtime",
        "identifier": "pkg:github/actions/go-dependency-submission"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/go-dependency-submission v2 action.yml",
          "url": "https://github.com/actions/go-dependency-submission/blob/v2/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/go-dependency-submission main action.yml",
          "url": "https://github.com/actions/go-dependency-submission/blob/main/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/go-dependency-submission v2.0.3 action.yml (runs.using: node20)",
          "url": "https://raw.githubusercontent.com/actions/go-dependency-submission/v2.0.3/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.go-dependency-submission.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.go-dependency-submission.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/go-dependency-submission?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/>=2.0.0|\u003c3.0.0. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/go-dependency-submission?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A published actions/go-dependency-submission release whose action.yml sets runs.using to node24"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/go-dependency-submission?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/go-dependency-submission."
          }
        }
      ]
    }
  ]
}
</script>
