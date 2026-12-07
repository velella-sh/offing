---
title: "GitHub Actions runner ubuntu-22.04-arm is scheduled for removal — dates, impact, migration"
description: "GitHub's announcement dates the retirement of the ubuntu-22.04-arm hosted runner label to 2027-04-17."
layout: doc
permalink: "/rules/github-actions.runner.ubuntu-22-04-arm.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.runner.ubuntu-22-04-arm.html"
image: "/assets/og/github-actions.runner.ubuntu-22-04-arm.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/github-actions.runner.ubuntu-22-04-arm.json"
---

# GitHub Actions runner ubuntu-22.04-arm is scheduled for removal

**Scheduled end of life** as of 2027-04-17. Source: [\[Ubuntu\] The Ubuntu 22 based runner images will begin deprecation on September 17th and will be fully unsupported by April 17th for GitHub Actions and Azure DevOps](https://github.com/actions/runner-images/issues/14254).

Check a version:

```bash
offing check pkg:generic/github-runner/ubuntu-22.04-arm
```

GitHub's announcement dates the retirement of the ubuntu-22.04-arm hosted runner label to 2027-04-17.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `github-actions` |
| Component | `pkg:generic/github-runner/ubuntu-22.04-arm` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2027-04-17 |
| Evidence last seen | 2026-12-06 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `runner-images` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `github-actions.runner.ubuntu-22-04-arm` |

## Sources

- [\[Ubuntu\] The Ubuntu 22 based runner images will begin deprecation on September 17th and will be fully unsupported by April 17th for GitHub Actions and Azure DevOps](https://github.com/actions/runner-images/issues/14254) (accessed 2026-12-06)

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.runner.ubuntu-22-04-arm`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-22-04-arm.html",
      "url": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-22-04-arm.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-22-04-arm.html",
      "headline": "GitHub Actions runner ubuntu-22.04-arm is scheduled for removal — dates, impact, migration",
      "description": "GitHub's announcement dates the retirement of the ubuntu-22.04-arm hosted runner label to 2027-04-17.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "github-actions",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "GitHub Actions runner ubuntu-22.04-arm is scheduled for removal",
        "identifier": "pkg:generic/github-runner/ubuntu-22.04-arm"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "[Ubuntu] The Ubuntu 22 based runner images will begin deprecation on September 17th and will be fully unsupported by April 17th for GitHub Actions and Azure DevOps",
          "url": "https://github.com/actions/runner-images/issues/14254"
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
      "@id": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-22-04-arm.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.runner.ubuntu-22-04-arm.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/github-runner/ubuntu-22.04-arm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-04-17. Affected versions: vers:semver/*. Source: [Ubuntu] The Ubuntu 22 based runner images will begin deprecation on September 17th and will be fully unsupported by April 17th for GitHub Actions and Azure DevOps (https://github.com/actions/runner-images/issues/14254)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/github-runner/ubuntu-22.04-arm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/github-runner/ubuntu-22.04-arm."
          }
        }
      ]
    }
  ]
}
</script>
