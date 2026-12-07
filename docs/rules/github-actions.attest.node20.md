---
title: "Unsupported actions/attest runtime — dates, impact, migration"
description: "v1 and v2 set runs.using to node20, as do the v0.1 tags. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v3 sets runs.using to node24."
layout: doc
permalink: "/rules/github-actions.attest.node20.html"
canonical_url: "https://velella.sh/offing/rules/github-actions.attest.node20.html"
image: "/assets/og/github-actions.attest.node20.svg"
review_date: "2026-11-15"
last_modified_at: "2026-11-15"
json_twin: "/rules/github-actions.attest.node20.json"
---

# Unsupported actions/attest runtime

**End of support** as of 2026-09-23. Replacement: actions/attest@v3 or later. Source: [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/).

Check a version:

```bash
offing check pkg:github/actions/attest
```

v1 and v2 set runs.using to node20, as do the v0.1 tags. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v3 sets runs.using to node24.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `github-actions` |
| Component | `pkg:github/actions/attest` |
| Affected versions | `vers:semver/<3.0.0` |
| Date from the source | 2026-09-23 |
| Replacement | actions/attest@v3 or later |
| Evidence last seen | 2026-11-15 |
| Reviewed | 2026-11-15 by unreviewed |
| Review due | 2027-11-15 (365 days after the last review) |
| Rule ID | `github-actions.attest.node20` |

## Sources

- [Node 20 is no longer available in GitHub Actions](https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/) (accessed 2026-11-15)
- [actions/attest v2 action.yml](https://github.com/actions/attest/blob/v2/action.yml) (accessed 2026-11-15)
- [actions/attest v3 action.yml](https://github.com/actions/attest/blob/v3/action.yml) (accessed 2026-11-15)

## Migration

**Constraints**

- Keep subject-path or subject-digest, predicate-type, and predicate. v2's action.yml adds subject-checksums, attestation-id, and attestation-url. v3 keeps those inputs and sets runs.using to node24.

**Steps**

1. **Upgrade attest.** Change the uses reference to actions/attest@v3 or a later major.
2. **Review attestation inputs.** Confirm subject, predicate, and bundle outputs against the v3 action.yml. v1 does not declare subject-checksums, attestation-id, or attestation-url.

**Verification**

- `git diff --check`: Validate the edited workflow diff.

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

This page is generated from [`registry/github-actions.json`](https://github.com/velella-sh/offing/blob/main/registry/github-actions.json), rule `github-actions.attest.node20`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/github-actions.attest.node20.html",
      "url": "https://velella.sh/offing/rules/github-actions.attest.node20.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/github-actions.attest.node20.html",
      "headline": "Unsupported actions/attest runtime — dates, impact, migration",
      "description": "v1 and v2 set runs.using to node20, as do the v0.1 tags. GitHub removed Node.js 20 from Actions runners on 2026-09-23. v3 sets runs.using to node24.",
      "inLanguage": "en",
      "dateModified": "2026-11-15",
      "keywords": [
        "end-of-support",
        "github-actions",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Unsupported actions/attest runtime",
        "identifier": "pkg:github/actions/attest"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node 20 is no longer available in GitHub Actions",
          "url": "https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/attest v2 action.yml",
          "url": "https://github.com/actions/attest/blob/v2/action.yml"
        },
        {
          "@type": "CreativeWork",
          "name": "actions/attest v3 action.yml",
          "url": "https://github.com/actions/attest/blob/v3/action.yml"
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
      "@id": "https://velella.sh/offing/rules/github-actions.attest.node20.html#faq",
      "url": "https://velella.sh/offing/rules/github-actions.attest.node20.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/actions/attest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-23. Affected versions: vers:semver/\u003c3.0.0. Source: Node 20 is no longer available in GitHub Actions (https://github.blog/changelog/2026-09-23-node-20-is-no-longer-available-in-github-actions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/actions/attest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "actions/attest@v3 or later"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/actions/attest?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/actions/attest."
          }
        }
      ]
    }
  ]
}
</script>
