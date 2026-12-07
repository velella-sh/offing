---
title: "Unsupported actions/delete-package-versions runtime (<3.0.0) — dates, impact, migration"
description: "v1 and v2 set runs.using to node12. GitHub removed Node.js 12 from Actions runners on 2023-08-14."
layout: doc
permalink: "/rules/github-actions.delete-package-versions.node12.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.delete-package-versions.node12.html"
image: "/assets/og/github-actions.delete-package-versions.node12.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.delete-package-versions.node12.json"
---

# Unsupported actions/delete-package-versions runtime

**End of support** as of 2023-08-14. Replacement: No supported major of actions/delete-package-versions is published. Source: [Removal of Node12 from the Actions runner](https://github.blog/changelog/2023-07-16-github-actions-removal-of-node12-from-the-actions-runner/).

Check a version:

```bash
offing check pkg:github/actions/delete-package-versions
```

v1 and v2 set runs.using to node12. GitHub removed Node.js 12 from Actions runners on 2023-08-14.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/delete-package-versions` |
| Affected versions | `vers:semver/<3.0.0` |
| Date from the source | 2023-08-14 |
| Replacement | No supported major of actions/delete-package-versions is published |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.delete-package-versions.node12` |

## Sources

- [Removal of Node12 from the Actions runner](https://github.blog/changelog/2023-07-16-github-actions-removal-of-node12-from-the-actions-runner/) (accessed 2026-11-15)
- [actions/delete-package-versions v2 action.yml](https://github.com/actions/delete-package-versions/blob/v2/action.yml) (accessed 2026-11-15)
- [actions/delete-package-versions v5.0.0 action.yml (runs.using: node20)](https://raw.githubusercontent.com/actions/delete-package-versions/v5.0.0/action.yml) (accessed 2026-12-06)

## Migration

**Constraints**

- No published major sets runs.using to node24. v5 and the default branch both set it to node20.

**Steps**

1. **Stop pinning a retired major.** Do not move to v5. Keep package-name, package-type, token, and the version-selection inputs until a release sets runs.using to node24.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/delete-package-versions runtime](github-actions.delete-package-versions.node16.html)
- [Unsupported actions/delete-package-versions runtime](github-actions.delete-package-versions.node20.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.delete-package-versions.node12`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.delete-package-versions.node12.html",
      "url": "https://velella.sh/offing/rules/github-actions.delete-package-versions.node12.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.delete-package-versions.node12.html",
      "headline": "Unsupported actions/delete-package-versions runtime (\u003c3.0.0) — dates, impact, migration",
      "description": "v1 and v2 set runs.using to node12. GitHub removed Node.js 12 from Actions runners on 2023-08-14.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/delete-package-versions runtime",
        "identifier": "pkg:github/actions/delete-package-versions"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Removal of Node12 from the Actions runner",
          "url": "https://github.blog/changelog/2023-07-16-github-actions-removal-of-node12-from-the-actions-runner/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/delete-package-versions v2 action.yml",
          "url": "https://github.com/actions/delete-package-versions/blob/v2/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/delete-package-versions v5.0.0 action.yml (runs.using: node20)",
          "url": "https://raw.githubusercontent.com/actions/delete-package-versions/v5.0.0/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.delete-package-versions.node12.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.delete-package-versions.node12.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/delete-package-versions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2023-08-14. Affected versions: vers:semver/\u003c3.0.0. Source: Removal of Node12 from the Actions runner (https://github.blog/changelog/2023-07-16-github-actions-removal-of-node12-from-the-actions-runner/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/delete-package-versions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "No supported major of actions/delete-package-versions is published"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/delete-package-versions?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/delete-package-versions."
          }
        }
      ]
    }
  ]
}
</script>
