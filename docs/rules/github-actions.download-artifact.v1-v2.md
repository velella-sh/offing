---
title: "Removed actions/download-artifact v1 and v2 — dates, impact, migration"
description: "v1 and v2 of actions/download-artifact were removed on 2024-06-30. This removal does not affect GitHub Enterprise Server. v3 was removed later, on 2025-01-30."
layout: doc
permalink: "/rules/github-actions.download-artifact.v1-v2.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.download-artifact.v1-v2.html"
image: "/assets/og/github-actions.download-artifact.v1-v2.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.download-artifact.v1-v2.json"
---

# Removed actions/download-artifact v1 and v2

**Removed** as of 2024-06-30. Replacement: actions/download-artifact@v7 or later. Source: [Deprecation notice: v1 and v2 of the artifact actions](https://github.blog/changelog/2024-02-13-deprecation-notice-v1-and-v2-of-the-artifact-actions/).

Check a version:

```bash
offing check pkg:github/actions/download-artifact
```

v1 and v2 of actions/download-artifact were removed on 2024-06-30. This removal does not affect GitHub Enterprise Server. v3 was removed later, on 2025-01-30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | critical |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/download-artifact` |
| Affected versions | `vers:semver/<3.0.0` |
| Date from the source | 2024-06-30 |
| Replacement | actions/download-artifact@v7 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.download-artifact.v1-v2` |

## Sources

- [Deprecation notice: v1 and v2 of the artifact actions](https://github.blog/changelog/2024-02-13-deprecation-notice-v1-and-v2-of-the-artifact-actions/) (accessed 2026-11-15)
- [actions/download-artifact v7.0.0 Node.js 24 action manifest](https://github.com/actions/download-artifact/blob/v7.0.0/action.yml) (accessed 2026-11-15)

## Migration

**Constraints**

- Preserve artifact selection, download paths, merge behavior, and downstream file locations.

**Steps**

1. **Upgrade download-artifact.** On GitHub.com, change the uses reference to actions/download-artifact@v7 or a later supported release.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/download-artifact runtime](github-actions.download-artifact.node20.html)
- [Retired actions/download-artifact release](github-actions.download-artifact.retired.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.download-artifact.v1-v2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.download-artifact.v1-v2.html",
      "url": "https://velella.sh/offing/rules/github-actions.download-artifact.v1-v2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.download-artifact.v1-v2.html",
      "headline": "Removed actions/download-artifact v1 and v2 — dates, impact, migration",
      "description": "v1 and v2 of actions/download-artifact were removed on 2024-06-30. This removal does not affect GitHub Enterprise Server. v3 was removed later, on 2025-01-30.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "removed",
        "github-actions",
        "critical"
      ],
      "about": {
        "@type": "Thing",
        "name": "Removed actions/download-artifact v1 and v2",
        "identifier": "pkg:github/actions/download-artifact"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Deprecation notice: v1 and v2 of the artifact actions",
          "url": "https://github.blog/changelog/2024-02-13-deprecation-notice-v1-and-v2-of-the-artifact-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/download-artifact v7.0.0 Node.js 24 action manifest",
          "url": "https://github.com/actions/download-artifact/blob/v7.0.0/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.download-artifact.v1-v2.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.download-artifact.v1-v2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/download-artifact?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-06-30. Affected versions: vers:semver/\u003c3.0.0. Source: Deprecation notice: v1 and v2 of the artifact actions (https://github.blog/changelog/2024-02-13-deprecation-notice-v1-and-v2-of-the-artifact-actions/)."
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
