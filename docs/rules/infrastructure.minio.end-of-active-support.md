---
title: "MinIO Community Edition entered maintenance mode — dates, impact, migration"
description: "MinIO announced maintenance-only development for the Community Edition on 2025-12-03. The announcement allows review of critical security fixes case by case."
layout: doc
permalink: "/rules/infrastructure.minio.end-of-active-support.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.minio.end-of-active-support.html"
image: "/assets/og/infrastructure.minio.end-of-active-support.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.minio.end-of-active-support.json"
---

# MinIO Community Edition entered maintenance mode

**End of active support** as of 2025-12-03. Source: [MinIO Community Edition maintenance announcement](https://github.com/minio/minio/commit/27742d469462e1561c776f88ca7a1f26816d69e2).

Check a version:

```bash
offing check pkg:generic/minio
```

MinIO announced maintenance-only development for the Community Edition on 2025-12-03. The announcement allows review of critical security fixes case by case.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of active support |
| Severity | medium |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/minio` |
| Affected versions | `vers:semver/*` |
| Date from the source | 2025-12-03 |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.minio.end-of-active-support` |

## Sources

- [MinIO Community Edition maintenance announcement](https://github.com/minio/minio/commit/27742d469462e1561c776f88ca7a1f26816d69e2) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Same ecosystem

- [Helm 2 regular bug fixes ended](infrastructure.helm.end-of-active-support-2.html)
- [Helm 3 regular bug fixes ended](infrastructure.helm.end-of-active-support-3.html)
- [Helm 2 security support ended](infrastructure.helm.eol-2.html)
- [Helm 3 security support ends](infrastructure.helm.eol-3.html)
- [CIP Linux 4.19 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.19.html)
- [CIP Linux 4.4 SLTS projected end of life](infrastructure.linux-cip.slts-eol-4.4.html)
- [CIP Linux 5.10 SLTS projected end of life](infrastructure.linux-cip.slts-eol-5.10.html)
- [CIP Linux 6.1 SLTS projected end of life](infrastructure.linux-cip.slts-eol-6.1.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.minio.end-of-active-support`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.minio.end-of-active-support.html",
      "url": "https://velella.sh/offing/rules/infrastructure.minio.end-of-active-support.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.minio.end-of-active-support.html",
      "headline": "MinIO Community Edition entered maintenance mode — dates, impact, migration",
      "description": "MinIO announced maintenance-only development for the Community Edition on 2025-12-03. The announcement allows review of critical security fixes case by case.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-active-support",
        "infrastructure",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "MinIO Community Edition entered maintenance mode",
        "identifier": "pkg:generic/minio"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "MinIO Community Edition maintenance announcement",
          "url": "https://github.com/minio/minio/commit/27742d469462e1561c776f88ca7a1f26816d69e2"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/infrastructure.minio.end-of-active-support.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.minio.end-of-active-support.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/minio?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of active support as of 2025-12-03. Affected versions: vers:semver/*. Source: MinIO Community Edition maintenance announcement (https://github.com/minio/minio/commit/27742d469462e1561c776f88ca7a1f26816d69e2)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/minio?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/minio."
          }
        }
      ]
    }
  ]
}
</script>
