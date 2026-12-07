---
title: "actions/upload-release-asset is archived — dates, impact, migration"
description: "The owner archived the GitHub Action repository actions/upload-release-asset. The archive flag does not give a retirement date."
layout: doc
permalink: "/rules/github-actions.archived.actions.upload-release-asset.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.archived.actions.upload-release-asset.html"
image: "/assets/og/github-actions.archived.actions.upload-release-asset.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.archived.actions.upload-release-asset.json"
---

# actions/upload-release-asset is archived

**End of life.** The source gives no day. Source: [GitHub repository: actions/upload-release-asset](https://github.com/actions/upload-release-asset).

Check a version:

```bash
offing check pkg:github/actions/upload-release-asset
```

The owner archived the GitHub Action repository actions/upload-release-asset. The archive flag does not give a retirement date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/upload-release-asset` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `actions-archived` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.archived.actions.upload-release-asset` |

## Sources

- [GitHub repository: actions/upload-release-asset](https://github.com/actions/upload-release-asset) (accessed 2026-12-06)
- [GitHub archived flag: actions/upload-release-asset](https://api.github.com/repos/actions/upload-release-asset) (accessed 2026-12-06)
- [Owner README naming the successor](https://github.com/actions/upload-release-asset#readme) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.archived.actions.upload-release-asset`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.archived.actions.upload-release-asset.html",
      "url": "https://velella.sh/offing/rules/github-actions.archived.actions.upload-release-asset.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.archived.actions.upload-release-asset.html",
      "headline": "actions/upload-release-asset is archived — dates, impact, migration",
      "description": "The owner archived the GitHub Action repository actions/upload-release-asset. The archive flag does not give a retirement date.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "github-actions",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "actions/upload-release-asset is archived",
        "identifier": "pkg:github/actions/upload-release-asset"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "GitHub repository: actions/upload-release-asset",
          "url": "https://github.com/actions/upload-release-asset"
        },
        {
          "@type": "CreativeWork",
          "name": "GitHub archived flag: actions/upload-release-asset",
          "url": "https://api.github.com/repos/actions/upload-release-asset"
        },
        {
          "@type": "CreativeWork",
          "name": "Owner README naming the successor",
          "url": "https://github.com/actions/upload-release-asset#readme"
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
      "@id": "https://velella.sh/offing/rules/github-actions.archived.actions.upload-release-asset.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.archived.actions.upload-release-asset.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/upload-release-asset?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/*. Source: GitHub repository: actions/upload-release-asset (https://github.com/actions/upload-release-asset)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/upload-release-asset?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/upload-release-asset."
          }
        }
      ]
    }
  ]
}
</script>
