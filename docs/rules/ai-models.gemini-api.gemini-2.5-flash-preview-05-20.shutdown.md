---
title: "gemini-2.5-flash-preview-05-20 shutdown — dates, impact, migration"
description: "The provider lists this model ID as retired."
layout: doc
permalink: "/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html"
image: "/assets/og/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.json"
---

# gemini-2.5-flash-preview-05-20 shutdown

**End of life** as of 2025-11-18. Replacement: gemini-3.6-flash. Source: [Gemini API deprecations](https://aistudio.google.com/docs/deprecations.md).

Check a version:

```bash
offing check pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20
```

The provider lists this model ID as retired.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20` |
| Affected versions | `vers:lexicographic/gemini-2.5-flash-preview-05-20` |
| Date from the source | 2025-11-18 |
| Replacement | gemini-3.6-flash |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-gemini-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown` |

## Sources

- [Gemini API deprecations](https://aistudio.google.com/docs/deprecations.md) (accessed 2026-12-20)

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

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html",
      "url": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html",
      "headline": "gemini-2.5-flash-preview-05-20 shutdown — dates, impact, migration",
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
        "name": "gemini-2.5-flash-preview-05-20 shutdown",
        "identifier": "pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Gemini API deprecations",
          "url": "https://aistudio.google.com/docs/deprecations.md"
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
      "@id": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-flash-preview-05-20.shutdown.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-11-18. Affected versions: vers:lexicographic/gemini-2.5-flash-preview-05-20. Source: Gemini API deprecations (https://aistudio.google.com/docs/deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "gemini-3.6-flash"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/gemini-api/gemini-2.5-flash-preview-05-20."
          }
        }
      ]
    }
  ]
}
</script>
