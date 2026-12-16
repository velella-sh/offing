---
title: "Azure Pipelines macOS-14 hosted image removal on 2026-11-23 — dates, impact, migration"
description: "Microsoft set November 23, 2026 as the final removal date for the Azure Pipelines macOS-14 hosted image. The deprecation schedule moved the final removal date from November 2 to November 23, 2026."
layout: doc
permalink: "/rules/ci-images.azure-pipelines.macos-14.html"
canonical_url: "https://velella.sh/offing/rules/ci-images.azure-pipelines.macos-14.html"
image: "/assets/og/ci-images.azure-pipelines.macos-14.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/ci-images.azure-pipelines.macos-14.json"
---

# Azure Pipelines macOS-14 hosted image removal on 2026-11-23

**Removed** as of 2026-11-23. Replacement: macos-latest or macos-15. Source: [Microsoft-hosted image deprecation schedule](https://learn.microsoft.com/en-us/azure/devops/pipelines/agents/hosted-deprecation-schedule?view=azure-devops).

Check a version:

```bash
offing check pkg:generic/azure-pipelines/macos-image
```

Microsoft set November 23, 2026 as the final removal date for the Azure Pipelines macOS-14 hosted image. The deprecation schedule moved the final removal date from November 2 to November 23, 2026.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | low |
| Ecosystem | `ci-images` |
| Component | `pkg:generic/azure-pipelines/macos-image` |
| Affected versions | `vers:intdot/14` |
| Date from the source | 2026-11-23 |
| Replacement | macos-latest or macos-15 |
| Evidence last seen | 2026-11-07 |
| Reviewed | 2026-12-09 by ebb-gates@5 |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `ci-images.azure-pipelines.macos-14` |

## Sources

- [Microsoft-hosted image deprecation schedule](https://learn.microsoft.com/en-us/azure/devops/pipelines/agents/hosted-deprecation-schedule?view=azure-devops) (accessed 2026-12-09)
- [Microsoft-hosted agents for Azure Pipelines](https://learn.microsoft.com/en-us/azure/devops/pipelines/agents/hosted?view=azure-devops) (accessed 2026-12-09)

## Migration

**Constraints**

- Change only Microsoft-hosted pool.vmImage labels. The macOS 14 schedule does not apply to self-hosted macOS 14 agents.
- The macos-14 removal date was 2026-11-23. Use macos-latest or macos-15 for Microsoft-hosted pools.

**Steps**

1. **Retarget the hosted image.** Change the reported pool.vmImage from macos-14 to macos-latest or macos-15 (see the replacement).
2. **Align other Azure Pipelines pools.** Update every other azure-pipelines.yml pool, including stage and job pools, that still pins macos-14. Leave self-hosted pool names unchanged.

**Verification**

- `gitlab-ci-lint || circleci config validate`: Lint .gitlab-ci.yml with gitlab-ci-lint, or .circleci/config.yml with circleci config validate, when the repository has that file. Azure Pipelines has no equivalent local validator: queue the pipeline and confirm the job uses the replacement vmImage.

## Detected by

The `ci-images` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Azure Pipelines macOS 13 Ventura hosted image is retired](ci-images.azure-pipelines.macos-13.html)

### Same ecosystem

- [Azure Pipelines Ubuntu 20.04 hosted image is retired](ci-images.azure-pipelines.ubuntu-20.04.html)
- [Azure Pipelines Ubuntu 22.04 hosted image is scheduled for removal](ci-images.azure-pipelines.ubuntu-22.04.html)
- [Azure Pipelines Windows Server 2019 hosted image is retired](ci-images.azure-pipelines.windows-2019.html)


## Data

This page is generated from [`registry/ci-images.json`](https://github.com/velella-sh/offing/blob/main/registry/ci-images.json), rule `ci-images.azure-pipelines.macos-14`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ci-images.azure-pipelines.macos-14.html",
      "url": "https://velella.sh/offing/rules/ci-images.azure-pipelines.macos-14.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ci-images.azure-pipelines.macos-14.html",
      "headline": "Azure Pipelines macOS-14 hosted image removal on 2026-11-23 — dates, impact, migration",
      "description": "Microsoft set November 23, 2026 as the final removal date for the Azure Pipelines macOS-14 hosted image. The deprecation schedule moved the final removal date from November 2 to November 23, 2026.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "removed",
        "ci-images",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure Pipelines macOS-14 hosted image removal on 2026-11-23",
        "identifier": "pkg:generic/azure-pipelines/macos-image"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Microsoft-hosted image deprecation schedule",
          "url": "https://learn.microsoft.com/en-us/azure/devops/pipelines/agents/hosted-deprecation-schedule?view=azure-devops"
        },
        {
          "@type": "CreativeWork",
          "name": "Microsoft-hosted agents for Azure Pipelines",
          "url": "https://learn.microsoft.com/en-us/azure/devops/pipelines/agents/hosted?view=azure-devops"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/ci-images.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/ci-images.azure-pipelines.macos-14.html#faq",
      "url": "https://velella.sh/offing/rules/ci-images.azure-pipelines.macos-14.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/azure-pipelines/macos-image?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2026-11-23. Affected versions: vers:intdot/14. Source: Microsoft-hosted image deprecation schedule (https://learn.microsoft.com/en-us/azure/devops/pipelines/agents/hosted-deprecation-schedule?view=azure-devops)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/azure-pipelines/macos-image?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "macos-latest or macos-15"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/azure-pipelines/macos-image?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/azure-pipelines/macos-image."
          }
        }
      ]
    }
  ]
}
</script>
