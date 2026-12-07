---
title: "Unsupported actions/configure-pages runtime — dates, impact, migration"
description: "This release predates the action's Node.js 24 runtime. GitHub no longer provides Node.js 20 on Actions runners."
layout: doc
permalink: "/rules/github-actions.configure-pages.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.configure-pages.node20.html"
image: "/assets/og/github-actions.configure-pages.node20.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.configure-pages.node20.json"
---

# Unsupported actions/configure-pages runtime

**End of support** as of 2026-09-23. Replacement: actions/configure-pages@v6 or later. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/configure-pages
```

This release predates the action's Node.js 24 runtime. GitHub no longer provides Node.js 20 on Actions runners. On GitHub.com, custom Pages workflows must use actions/upload-pages-artifact@v3 and actions/deploy-pages@v4 from 2025-01-30. That requirement does not affect GitHub Enterprise Server.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/configure-pages` |
| Affected versions | `vers:semver/<6.0.0` |
| Date from the source | 2026-09-23 |
| Replacement | actions/configure-pages@v6 or later |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.configure-pages.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/configure-pages v6.0.0 release notes](https://github.com/actions/configure-pages/releases/tag/v6.0.0) (accessed 2026-11-15)
- [Deprecation notice: GitHub Pages actions to require artifacts actions v4 on GitHub.com](https://github.blog/changelog/2024-12-05-deprecation-notice-github-pages-actions-to-require-artifacts-actions-v4-on-github-com/) (accessed 2026-11-15)

## Migration

**Constraints**

- Preserve the Pages site configuration and static-site generator inputs when upgrading.

**Steps**

1. **Upgrade configure-pages.** Change the uses reference to actions/configure-pages@v6 or a later supported major.
2. **Review configure-pages inputs.** Compare configured inputs with the target release and update renamed or changed options; confirm the runner meets the release's minimum version.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.configure-pages.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.configure-pages.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.configure-pages.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.configure-pages.node20.html",
      "headline": "Unsupported actions/configure-pages runtime — dates, impact, migration",
      "description": "This release predates the action's Node.js 24 runtime. GitHub no longer provides Node.js 20 on Actions runners.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/configure-pages runtime",
        "identifier": "pkg:github/actions/configure-pages"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/configure-pages v6.0.0 release notes",
          "url": "https://github.com/actions/configure-pages/releases/tag/v6.0.0"
        },
        {
          "@type": "CreativeWork",
          "name": "Deprecation notice: GitHub Pages actions to require artifacts actions v4 on GitHub.com",
          "url": "https://github.blog/changelog/2024-12-05-deprecation-notice-github-pages-actions-to-require-artifacts-actions-v4-on-github-com/"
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
      "@id": "https://velella.sh/offing/rules/github-actions.configure-pages.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.configure-pages.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/configure-pages?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/\u003c6.0.0. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/configure-pages?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/configure-pages@v6 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/configure-pages?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/configure-pages."
          }
        }
      ]
    }
  ]
}
</script>
