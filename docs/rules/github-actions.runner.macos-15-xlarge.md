---
title: "GitHub Actions runner macos-15-xlarge is scheduled for removal — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the macos-15-xlarge hosted runner label to 2027-11-29."
layout: doc
permalink: "/rules/github-actions.runner.macos-15-xlarge.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.macos-15-xlarge.html"
image: "/assets/og/github-actions.runner.macos-15-xlarge.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.macos-15-xlarge.json"
---

# GitHub Actions runner macos-15-xlarge is scheduled for removal

**Scheduled end of life** as of 2027-11-29. Source: [\[macOS\] The macOS 15 Sequoia based runner images will begin deprecation on August 2 and will be fully unsupported by November 29, 2027](https://github.com/actions/runner-images/issues/15456).

Check a version:

```bash
offing check pkg:generic/github-runner/macos-15-xlarge
```

GitHub's announcement dates the retirement of the macos-15-xlarge hosted runner label to 2027-11-29.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/macos-15-xlarge` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2027-11-29 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.macos-15-xlarge` |

## Sources

- [\[macOS\] The macOS 15 Sequoia based runner images will begin deprecation on August 2 and will be fully unsupported by November 29, 2027](https://github.com/actions/runner-images/issues/15456) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.macos-15-xlarge`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-15-xlarge.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-15-xlarge.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.macos-15-xlarge.html",
      "headline": "GitHub Actions runner macos-15-xlarge is scheduled for removal — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the macos-15-xlarge hosted runner label to 2027-11-29.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "github-actions",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner macos-15-xlarge is scheduled for removal",
        "identifier": "pkg:generic/github-runner/macos-15-xlarge"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "[macOS] The macOS 15 Sequoia based runner images will begin deprecation on August 2 and will be fully unsupported by November 29, 2027",
          "url": "https://github.com/actions/runner-images/issues/15456"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.macos-15-xlarge.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.macos-15-xlarge.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/macos-15-xlarge?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-11-29. Affected versions: vers:semver/*. Source: [macOS] The macOS 15 Sequoia based runner images will begin deprecation on August 2 and will be fully unsupported by November 29, 2027 (https://github.com/actions/runner-images/issues/15456)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/macos-15-xlarge?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/macos-15-xlarge."
          }
        }
      ]
    }
  ]
}
</script>
