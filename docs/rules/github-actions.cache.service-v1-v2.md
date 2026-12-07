---
title: "Retired actions/cache service — dates, impact, migration"
description: "v1 and v2 of the actions/cache service were retired on 2025-03-01. Brownouts ran on 2025-02-04, 2025-02-11, and 2025-02-18. This retirement does not affect GitHub Enterprise Server."
layout: doc
permalink: "/rules/github-actions.cache.service-v1-v2.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.cache.service-v1-v2.html"
image: "/assets/og/github-actions.cache.service-v1-v2.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.cache.service-v1-v2.json"
---

# Retired actions/cache service

**Removed** as of 2025-03-01. Replacement: actions/cache@v5 or later. Source: [Notice of upcoming deprecations and changes in GitHub Actions services](https://github.blog/changelog/2024-09-16-notice-of-upcoming-deprecations-and-changes-in-github-actions-services/).

Check a version:

```bash
offing check pkg:github/actions/cache
```

v1 and v2 of the actions/cache service were retired on 2025-03-01. Brownouts ran on 2025-02-04, 2025-02-11, and 2025-02-18. This retirement does not affect GitHub Enterprise Server.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | critical |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/cache` |
| Affected versions | `vers:semver/<3.0.0` |
| Date from the source | 2025-03-01 |
| Replacement | actions/cache@v5 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.cache.service-v1-v2` |

## Sources

- [Notice of upcoming deprecations and changes in GitHub Actions services](https://github.blog/changelog/2024-09-16-notice-of-upcoming-deprecations-and-changes-in-github-actions-services/) (accessed 2026-11-15)
- [Notice of upcoming releases and breaking changes for GitHub Actions](https://github.blog/changelog/2024-12-05-notice-of-upcoming-releases-and-breaking-changes-for-github-actions/) (accessed 2026-11-15)
- [actions/cache v5.0.0 Node.js 24 action manifest](https://github.com/actions/cache/blob/v5.0.0/action.yml) (accessed 2026-11-15)

## Migration

**Constraints**

- Preserve cache keys, restore-key ordering, paths, and cache-hit dependent control flow.

**Steps**

1. **Move off the retired cache service.** On GitHub.com, change the uses reference to actions/cache@v5 or a later supported release.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Unsupported actions/cache runtime](github-actions.cache.node20.html)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.cache.service-v1-v2`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.cache.service-v1-v2.html",
      "url": "https://velella.sh/offing/rules/github-actions.cache.service-v1-v2.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.cache.service-v1-v2.html",
      "headline": "Retired actions/cache service — dates, impact, migration",
      "description": "v1 and v2 of the actions/cache service were retired on 2025-03-01. Brownouts ran on 2025-02-04, 2025-02-11, and 2025-02-18. This retirement does not affect GitHub Enterprise Server.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "removed",
        "github-actions",
        "critical"
      ],
      "about": {
        "@type": "Thing",
        "name": "Retired actions/cache service",
        "identifier": "pkg:github/actions/cache"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Notice of upcoming deprecations and changes in GitHub Actions services",
          "url": "https://github.blog/changelog/2024-09-16-notice-of-upcoming-deprecations-and-changes-in-github-actions-services/"
        },
        {
          "@type": "CreativeWork",
          "name": "Notice of upcoming releases and breaking changes for GitHub Actions",
          "url": "https://github.blog/changelog/2024-12-05-notice-of-upcoming-releases-and-breaking-changes-for-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/cache v5.0.0 Node.js 24 action manifest",
          "url": "https://github.com/actions/cache/blob/v5.0.0/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.cache.service-v1-v2.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.cache.service-v1-v2.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2025-03-01. Affected versions: vers:semver/\u003c3.0.0. Source: Notice of upcoming deprecations and changes in GitHub Actions services (https://github.blog/changelog/2024-09-16-notice-of-upcoming-deprecations-and-changes-in-github-actions-services/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/cache@v5 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/cache?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/cache."
          }
        }
      ]
    }
  ]
}
</script>
