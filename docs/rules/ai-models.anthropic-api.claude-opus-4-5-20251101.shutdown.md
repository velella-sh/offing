---
title: "claude-opus-4-5-20251101 shutdown — dates, impact, migration"
description: "The provider lists a shutdown date for this model ID."
layout: doc
permalink: "/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html"
image: "/assets/og/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.json"
---

# claude-opus-4-5-20251101 shutdown

**Scheduled end of life** as of 2027-01-22. Replacement: claude-opus-5-5. Source: [Claude API model deprecations](https://platform.claude.com/docs/en/about-claude/model-deprecations.md).

Check a version:

```bash
offing check pkg:generic/anthropic-api/claude-opus-4-5-20251101
```

The provider lists a shutdown date for this model ID.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/anthropic-api/claude-opus-4-5-20251101` |
| Affected versions | `vers:lexicographic/claude-opus-4-5-20251101` |
| Date from the source | 2027-01-22 |
| Replacement | claude-opus-5-5 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-anthropic-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown` |

## Sources

- [Claude API model deprecations](https://platform.claude.com/docs/en/about-claude/model-deprecations.md) (accessed 2026-12-20)

## Detected by

No built-in detector reads `ai-models` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json).

## Related

### Same ecosystem

- [claude-1.0 shutdown](ai-models.anthropic-api.claude-1.0.shutdown.html)
- [claude-1.1 shutdown](ai-models.anthropic-api.claude-1.1.shutdown.html)
- [claude-1.2 shutdown](ai-models.anthropic-api.claude-1.2.shutdown.html)
- [claude-1.3 shutdown](ai-models.anthropic-api.claude-1.3.shutdown.html)
- [claude-2.0 shutdown](ai-models.anthropic-api.claude-2.0.shutdown.html)
- [claude-2.1 shutdown](ai-models.anthropic-api.claude-2.1.shutdown.html)
- [claude-3-5-haiku-20241022 shutdown](ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html)
- [claude-3-5-sonnet-20240620 shutdown](ai-models.anthropic-api.claude-3-5-sonnet-20240620.shutdown.html)


## Data

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html",
      "url": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html",
      "headline": "claude-opus-4-5-20251101 shutdown — dates, impact, migration",
      "description": "The provider lists a shutdown date for this model ID.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "ai-models",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "claude-opus-4-5-20251101 shutdown",
        "identifier": "pkg:generic/anthropic-api/claude-opus-4-5-20251101"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Claude API model deprecations",
          "url": "https://platform.claude.com/docs/en/about-claude/model-deprecations.md"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/ai-models.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-opus-4-5-20251101.shutdown.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/anthropic-api/claude-opus-4-5-20251101?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-01-22. Affected versions: vers:lexicographic/claude-opus-4-5-20251101. Source: Claude API model deprecations (https://platform.claude.com/docs/en/about-claude/model-deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/anthropic-api/claude-opus-4-5-20251101?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "claude-opus-5-5"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/anthropic-api/claude-opus-4-5-20251101?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/anthropic-api/claude-opus-4-5-20251101."
          }
        }
      ]
    }
  ]
}
</script>
