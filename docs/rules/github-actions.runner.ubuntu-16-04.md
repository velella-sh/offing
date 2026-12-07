---
title: "GitHub Actions runner ubuntu-16.04 is retired — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the ubuntu-16.04 hosted runner label to 2021-09-20."
layout: doc
permalink: "/rules/github-actions.runner.ubuntu-16-04.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.ubuntu-16-04.html"
image: "/assets/og/github-actions.runner.ubuntu-16-04.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.ubuntu-16-04.json"
---

# GitHub Actions runner ubuntu-16.04 is retired

**Removed** as of 2021-09-20. Source: [Ubuntu 16.04 environment will be removed on September 20, 2021](https://github.com/actions/runner-images/issues/3287).

Check a version:

```bash
offing check pkg:generic/github-runner/ubuntu-16.04
```

GitHub's announcement dates the retirement of the ubuntu-16.04 hosted runner label to 2021-09-20.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/ubuntu-16.04` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2021-09-20 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.ubuntu-16-04` |

## Sources

- [Ubuntu 16.04 environment will be removed on September 20, 2021](https://github.com/actions/runner-images/issues/3287) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.ubuntu-16-04`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-16-04.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-16-04.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-16-04.html",
      "headline": "GitHub Actions runner ubuntu-16.04 is retired — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the ubuntu-16.04 hosted runner label to 2021-09-20.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner ubuntu-16.04 is retired",
        "identifier": "pkg:generic/github-runner/ubuntu-16.04"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Ubuntu 16.04 environment will be removed on September 20, 2021",
          "url": "https://github.com/actions/runner-images/issues/3287"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-16-04.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-16-04.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/ubuntu-16.04?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2021-09-20. Affected versions: vers:semver/*. Source: Ubuntu 16.04 environment will be removed on September 20, 2021 (https://github.com/actions/runner-images/issues/3287)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/ubuntu-16.04?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/ubuntu-16.04."
          }
        }
      ]
    }
  ]
}
</script>
