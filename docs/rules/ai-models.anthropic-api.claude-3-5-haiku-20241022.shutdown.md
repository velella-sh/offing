---
title: "claude-3-5-haiku-20241022 shutdown — dates, impact, migration"
description: "The provider lists this model ID as retired."
layout: doc
permalink: "/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html"
image: "/assets/og/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.json"
---

# claude-3-5-haiku-20241022 shutdown

**End of life** as of 2026-02-19. Replacement: claude-haiku-4-5-20251001. Source: [Claude API model deprecations](https://platform.claude.com/docs/en/about-claude/model-deprecations.md).

Check a version:

```bash
offing check pkg:generic/anthropic-api/claude-3-5-haiku-20241022
```

The provider lists this model ID as retired.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/anthropic-api/claude-3-5-haiku-20241022` |
| Affected versions | `vers:lexicographic/claude-3-5-haiku-20241022` |
| Date from the source | 2026-02-19 |
| Replacement | claude-haiku-4-5-20251001 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-anthropic-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown` |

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
- [claude-3-5-sonnet-20240620 shutdown](ai-models.anthropic-api.claude-3-5-sonnet-20240620.shutdown.html)
- [claude-3-5-sonnet-20241022 shutdown](ai-models.anthropic-api.claude-3-5-sonnet-20241022.shutdown.html)


## Data

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html",
      "url": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html",
      "headline": "claude-3-5-haiku-20241022 shutdown — dates, impact, migration",
      "description": "The provider lists this model ID as retired.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "ai-models",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "claude-3-5-haiku-20241022 shutdown",
        "identifier": "pkg:generic/anthropic-api/claude-3-5-haiku-20241022"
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
      "@id": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-3-5-haiku-20241022.shutdown.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/anthropic-api/claude-3-5-haiku-20241022?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-02-19. Affected versions: vers:lexicographic/claude-3-5-haiku-20241022. Source: Claude API model deprecations (https://platform.claude.com/docs/en/about-claude/model-deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/anthropic-api/claude-3-5-haiku-20241022?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "claude-haiku-4-5-20251001"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/anthropic-api/claude-3-5-haiku-20241022?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/anthropic-api/claude-3-5-haiku-20241022."
          }
        }
      ]
    }
  ]
}
</script>
