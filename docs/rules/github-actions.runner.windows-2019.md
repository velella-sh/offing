---
title: "GitHub Actions runner windows-2019 is retired — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the windows-2019 hosted runner label to 2025-06-30."
layout: doc
permalink: "/rules/github-actions.runner.windows-2019.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.windows-2019.html"
image: "/assets/og/github-actions.runner.windows-2019.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.windows-2019.json"
---

# GitHub Actions runner windows-2019 is retired

**Removed** as of 2025-06-30. Source: [The Windows 2019 Actions runner image will begin deprecation on 2025-06-01 and will be fully unsupported by 2025-06-30](https://github.com/actions/runner-images/issues/12045).

Check a version:

```bash
offing check pkg:generic/github-runner/windows-2019
```

GitHub's announcement dates the retirement of the windows-2019 hosted runner label to 2025-06-30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/windows-2019` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2025-06-30 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.windows-2019` |

## Sources

- [The Windows 2019 Actions runner image will begin deprecation on 2025-06-01 and will be fully unsupported by 2025-06-30](https://github.com/actions/runner-images/issues/12045) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.windows-2019`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.windows-2019.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.windows-2019.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.windows-2019.html",
      "headline": "GitHub Actions runner windows-2019 is retired — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the windows-2019 hosted runner label to 2025-06-30.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner windows-2019 is retired",
        "identifier": "pkg:generic/github-runner/windows-2019"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "The Windows 2019 Actions runner image will begin deprecation on 2025-06-01 and will be fully unsupported by 2025-06-30",
          "url": "https://github.com/actions/runner-images/issues/12045"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.windows-2019.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.windows-2019.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/windows-2019?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2025-06-30. Affected versions: vers:semver/*. Source: The Windows 2019 Actions runner image will begin deprecation on 2025-06-01 and will be fully unsupported by 2025-06-30 (https://github.com/actions/runner-images/issues/12045)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/windows-2019?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/windows-2019."
          }
        }
      ]
    }
  ]
}
</script>
