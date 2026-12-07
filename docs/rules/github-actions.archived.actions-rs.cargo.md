---
title: "actions-rs/cargo is archived — dates, impact, migration"
description: "The owner archived the GitHub Action repository actions-rs/cargo. The archive flag does not give a retirement date."
layout: doc
permalink: "/rules/github-actions.archived.actions-rs.cargo.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.archived.actions-rs.cargo.html"
image: "/assets/og/github-actions.archived.actions-rs.cargo.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.archived.actions-rs.cargo.json"
---

# actions-rs/cargo is archived

**End of life.** The source gives no day. Source: [GitHub repository: actions-rs/cargo](https://github.com/actions-rs/cargo).

Check a version:

```bash
offing check pkg:github/actions-rs/cargo
```

The owner archived the GitHub Action repository actions-rs/cargo. The archive flag does not give a retirement date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions-rs/cargo` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `actions-archived` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.archived.actions-rs.cargo` |

## Sources

- [GitHub repository: actions-rs/cargo](https://github.com/actions-rs/cargo) (accessed 2026-12-06)
- [GitHub archived flag: actions-rs/cargo](https://api.github.com/repos/actions-rs/cargo) (accessed 2026-12-06)

## Detected by

The `github-actions` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Unsupported softprops/action-gh-release runtime](github-actions.action-gh-release.node20.html)
- [Unsupported actions/add-to-project Node.js 16 runtime](github-actions.add-to-project.node16.html)
- [Unsupported actions/add-to-project Node.js 20 runtime](github-actions.add-to-project.node20.html)
- [Unsupported actions/ai-inference runtime](github-actions.ai-inference.node20.html)
- [8398a7/action-slack is archived](github-actions.archived.8398a7.action-slack.html)
- [actions-rs/grcov is archived](github-actions.archived.actions-rs.grcov.html)
- [actions-rs/toolchain is archived](github-actions.archived.actions-rs.toolchain.html)
- [actions/create-release is archived](github-actions.archived.actions.create-release.html)


## Data

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.archived.actions-rs.cargo`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.archived.actions-rs.cargo.html",
      "url": "https://velella.sh/offing/rules/github-actions.archived.actions-rs.cargo.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.archived.actions-rs.cargo.html",
      "headline": "actions-rs/cargo is archived — dates, impact, migration",
      "description": "The owner archived the GitHub Action repository actions-rs/cargo. The archive flag does not give a retirement date.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "github-actions",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "actions-rs/cargo is archived",
        "identifier": "pkg:github/actions-rs/cargo"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "GitHub repository: actions-rs/cargo",
          "url": "https://github.com/actions-rs/cargo"
        },
        {
          "@type": "CreativeWork",
          "name": "GitHub archived flag: actions-rs/cargo",
          "url": "https://api.github.com/repos/actions-rs/cargo"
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
      "@id": "https://velella.sh/offing/rules/github-actions.archived.actions-rs.cargo.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.archived.actions-rs.cargo.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions-rs/cargo?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:semver/*. Source: GitHub repository: actions-rs/cargo (https://github.com/actions-rs/cargo)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions-rs/cargo?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions-rs/cargo."
          }
        }
      ]
    }
  ]
}
</script>
