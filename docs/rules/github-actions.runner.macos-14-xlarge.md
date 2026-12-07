---
title: "GitHub Actions runner macos-14-xlarge is retired — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the macos-14-xlarge hosted runner label to 2026-11-02."
layout: doc
permalink: "/rules/github-actions.runner.macos-14-xlarge.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.macos-14-xlarge.html"
image: "/assets/og/github-actions.runner.macos-14-xlarge.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.macos-14-xlarge.json"
---

# GitHub Actions runner macos-14-xlarge is retired

**Removed** as of 2026-11-02. Source: [\[macOS\] macOS 14 Sonoma retirement: GitHub Actions and ADO arm64 on November 2; ADO Intel on November 23](https://github.com/actions/runner-images/issues/13518).

Check a version:

```bash
offing check pkg:generic/github-runner/macos-14-xlarge
```

GitHub's announcement dates the retirement of the macos-14-xlarge hosted runner label to 2026-11-02.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/macos-14-xlarge` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2026-11-02 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.macos-14-xlarge` |

## Sources

- [\[macOS\] macOS 14 Sonoma retirement: GitHub Actions and ADO arm64 on November 2; ADO Intel on November 23](https://github.com/actions/runner-images/issues/13518) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.macos-14-xlarge`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-14-xlarge.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-14-xlarge.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.macos-14-xlarge.html",
      "headline": "GitHub Actions runner macos-14-xlarge is retired — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the macos-14-xlarge hosted runner label to 2026-11-02.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner macos-14-xlarge is retired",
        "identifier": "pkg:generic/github-runner/macos-14-xlarge"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "[macOS] macOS 14 Sonoma retirement: GitHub Actions and ADO arm64 on November 2; ADO Intel on November 23",
          "url": "https://github.com/actions/runner-images/issues/13518"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-14-xlarge.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-14-xlarge.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/macos-14-xlarge?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2026-11-02. Affected versions: vers:semver/*. Source: [macOS] macOS 14 Sonoma retirement: GitHub Actions and ADO arm64 on November 2; ADO Intel on November 23 (https://github.com/actions/runner-images/issues/13518)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/macos-14-xlarge?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/macos-14-xlarge."
          }
        }
      ]
    }
  ]
}
</script>
