---
title: "GitHub Actions runner macos-10.15 is retired — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the macos-10.15 hosted runner label to 2022-12-01."
layout: doc
permalink: "/rules/github-actions.runner.macos-10-15.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.macos-10-15.html"
image: "/assets/og/github-actions.runner.macos-10-15.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.macos-10-15.json"
---

# GitHub Actions runner macos-10.15 is retired

**Removed** as of 2022-12-01. Source: [The macOS 10.15 Actions runner image will begin deprecation on 5/31/22 and will be fully unsupported by 12/1/22 for GitHub and ADO](https://github.com/actions/runner-images/issues/5583).

Check a version:

```bash
offing check pkg:generic/github-runner/macos-10.15
```

GitHub's announcement dates the retirement of the macos-10.15 hosted runner label to 2022-12-01.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/macos-10.15` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2022-12-01 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.macos-10-15` |

## Sources

- [The macOS 10.15 Actions runner image will begin deprecation on 5/31/22 and will be fully unsupported by 12/1/22 for GitHub and ADO](https://github.com/actions/runner-images/issues/5583) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.macos-10-15`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-10-15.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-10-15.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.macos-10-15.html",
      "headline": "GitHub Actions runner macos-10.15 is retired — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the macos-10.15 hosted runner label to 2022-12-01.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner macos-10.15 is retired",
        "identifier": "pkg:generic/github-runner/macos-10.15"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "The macOS 10.15 Actions runner image will begin deprecation on 5/31/22 and will be fully unsupported by 12/1/22 for GitHub and ADO",
          "url": "https://github.com/actions/runner-images/issues/5583"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-10-15.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-10-15.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/macos-10.15?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2022-12-01. Affected versions: vers:semver/*. Source: The macOS 10.15 Actions runner image will begin deprecation on 5/31/22 and will be fully unsupported by 12/1/22 for GitHub and ADO (https://github.com/actions/runner-images/issues/5583)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/macos-10.15?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/macos-10.15."
          }
        }
      ]
    }
  ]
}
</script>
