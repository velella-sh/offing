---
title: "gpt-4o-mini-transcribe-2025-12-15 shutdown — dates, impact, migration"
description: "The provider lists a shutdown date for this model ID."
layout: doc
permalink: "/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html"
image: "/assets/og/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.json"
---

# gpt-4o-mini-transcribe-2025-12-15 shutdown

**Scheduled end of life** as of 2027-02-26. Replacement: gpt-live-transcribe or gpt-transcribe. Source: [OpenAI API deprecations](https://developers.openai.com/api/docs/deprecations.md).

Check a version:

```bash
offing check pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15
```

The provider lists a shutdown date for this model ID.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15` |
| Affected versions | `vers:lexicographic/gpt-4o-mini-transcribe-2025-12-15` |
| Date from the source | 2027-02-26 |
| Replacement | gpt-live-transcribe or gpt-transcribe |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-openai-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown` |

## Sources

- [OpenAI API deprecations](https://developers.openai.com/api/docs/deprecations.md) (accessed 2026-12-20)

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

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html",
      "url": "https://velella.sh/offing/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html",
      "headline": "gpt-4o-mini-transcribe-2025-12-15 shutdown — dates, impact, migration",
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
        "name": "gpt-4o-mini-transcribe-2025-12-15 shutdown",
        "identifier": "pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "OpenAI API deprecations",
          "url": "https://developers.openai.com/api/docs/deprecations.md"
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
      "@id": "https://velella.sh/offing/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.openai-api.gpt-4o-mini-transcribe-2025-12-15.shutdown.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-02-26. Affected versions: vers:lexicographic/gpt-4o-mini-transcribe-2025-12-15. Source: OpenAI API deprecations (https://developers.openai.com/api/docs/deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "gpt-live-transcribe or gpt-transcribe"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/openai-api/gpt-4o-mini-transcribe-2025-12-15."
          }
        }
      ]
    }
  ]
}
</script>
