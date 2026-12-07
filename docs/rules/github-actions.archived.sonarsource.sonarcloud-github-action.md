---
title: "sonarsource/sonarcloud-github-action is archived — dates, impact, migration"
description: "The owner archived the GitHub Action repository sonarsource/sonarcloud-github-action. The archive flag does not give a retirement date."
layout: doc
permalink: "/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html"
image: "/assets/og/github-actions.archived.sonarsource.sonarcloud-github-action.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.archived.sonarsource.sonarcloud-github-action.json"
---

# sonarsource/sonarcloud-github-action is archived

**End of life.** The source gives no day. Source: [GitHub repository: sonarsource/sonarcloud-github-action](https://github.com/sonarsource/sonarcloud-github-action).

Check a version:

```bash
offing check pkg:github/sonarsource/sonarcloud-github-action
```

The owner archived the GitHub Action repository sonarsource/sonarcloud-github-action. The archive flag does not give a retirement date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `github-actions` |
| Component | `pkg:github/sonarsource/sonarcloud-github-action` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `actions-archived` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.archived.sonarsource.sonarcloud-github-action` |

## Sources

- [GitHub repository: sonarsource/sonarcloud-github-action](https://github.com/sonarsource/sonarcloud-github-action) (accessed 2026-12-06)
- [GitHub archived flag: sonarsource/sonarcloud-github-action](https://api.github.com/repos/sonarsource/sonarcloud-github-action) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.archived.sonarsource.sonarcloud-github-action`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html",
      "url": "https://velella.sh/offing/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html",
      "headline": "sonarsource/sonarcloud-github-action is archived — dates, impact, migration",
      "description": "The owner archived the GitHub Action repository sonarsource/sonarcloud-github-action. The archive flag does not give a retirement date.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "github-actions",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "sonarsource/sonarcloud-github-action is archived",
        "identifier": "pkg:github/sonarsource/sonarcloud-github-action"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "GitHub repository: sonarsource/sonarcloud-github-action",
          "url": "https://github.com/sonarsource/sonarcloud-github-action"
        },
        {
          "@type": "CreativeWork",
          "name": "GitHub archived flag: sonarsource/sonarcloud-github-action",
          "url": "https://api.github.com/repos/sonarsource/sonarcloud-github-action"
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
      "@id": "https://velella.sh/offing/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.archived.sonarsource.sonarcloud-github-action.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/sonarsource/sonarcloud-github-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/*. Source: GitHub repository: sonarsource/sonarcloud-github-action (https://github.com/sonarsource/sonarcloud-github-action)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/sonarsource/sonarcloud-github-action?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/sonarsource/sonarcloud-github-action."
          }
        }
      ]
    }
  ]
}
</script>
