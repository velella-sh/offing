---
title: "GitHub Actions runner macos-11 is retired — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the macos-11 hosted runner label to 2024-06-28."
layout: doc
permalink: "/rules/github-actions.runner.macos-11.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.macos-11.html"
image: "/assets/og/github-actions.runner.macos-11.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.macos-11.json"
---

# GitHub Actions runner macos-11 is retired

**Removed** as of 2024-06-28. Source: [Missing deprecation date for macos-11](https://github.com/actions/runner-images/issues/10097).

Check a version:

```bash
offing check pkg:generic/github-runner/macos-11
```

GitHub's announcement dates the retirement of the macos-11 hosted runner label to 2024-06-28.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/macos-11` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2024-06-28 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.macos-11` |

## Sources

- [Missing deprecation date for macos-11](https://github.com/actions/runner-images/issues/10097) (accessed 2026-12-06)
- [GitHub Changelog: macOS 11 removal on June 28, 2024](https://github.blog/changelog/2024-05-20-actions-upcoming-changes-to-github-hosted-macos-runners/#macos-11-deprecation-and-removal) (accessed 2026-12-06)
- [Runner Images maintainer confirms macOS 11 deprecation completed](https://github.com/actions/runner-images/issues/10097#issuecomment-2210754157) (accessed 2026-12-06)
- [python-casacore reports the macos-11 runner stopped on June 28, 2024](https://github.com/casacore/python-casacore/pull/271) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.macos-11`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-11.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-11.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.macos-11.html",
      "headline": "GitHub Actions runner macos-11 is retired — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the macos-11 hosted runner label to 2024-06-28.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner macos-11 is retired",
        "identifier": "pkg:generic/github-runner/macos-11"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Missing deprecation date for macos-11",
          "url": "https://github.com/actions/runner-images/issues/10097"
        },
        {
          "@type": "CreativeWork",
          "name": "GitHub Changelog: macOS 11 removal on June 28, 2024",
          "url": "https://github.blog/changelog/2024-05-20-actions-upcoming-changes-to-github-hosted-macos-runners/#macos-11-deprecation-and-removal"
        },
        {
          "@type": "CreativeWork",
          "name": "Runner Images maintainer confirms macOS 11 deprecation completed",
          "url": "https://github.com/actions/runner-images/issues/10097#issuecomment-2210754157"
        },
        {
          "@type": "CreativeWork",
          "name": "python-casacore reports the macos-11 runner stopped on June 28, 2024",
          "url": "https://github.com/casacore/python-casacore/pull/271"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-11.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-11.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/macos-11?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-06-28. Affected versions: vers:semver/*. Source: Missing deprecation date for macos-11 (https://github.com/actions/runner-images/issues/10097)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/macos-11?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/macos-11."
          }
        }
      ]
    }
  ]
}
</script>
