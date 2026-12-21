---
title: "gemini-3.1-flash-tts-preview shutdown — dates, impact, migration"
description: "The provider publishes this as the earliest possible shutdown date."
layout: doc
permalink: "/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html"
image: "/assets/og/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.json"
---

# gemini-3.1-flash-tts-preview shutdown

**Scheduled end of life** as of 2027-01-30. Replacement: gemini-3.8-flash-tts or gemini-3.8-flash-lite-tts. Source: [Gemini API deprecations](https://aistudio.google.com/docs/deprecations.md).

Check a version:

```bash
offing check pkg:generic/gemini-api/gemini-3.1-flash-tts-preview
```

The provider publishes this as the earliest possible shutdown date.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/gemini-api/gemini-3.1-flash-tts-preview` |
| Affected versions | `vers:lexicographic/gemini-3.1-flash-tts-preview` |
| Date from the source | 2027-01-30 |
| Replacement | gemini-3.8-flash-tts or gemini-3.8-flash-lite-tts |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-gemini-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown` |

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

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html",
      "url": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html",
      "headline": "gemini-3.1-flash-tts-preview shutdown — dates, impact, migration",
      "description": "The provider publishes this as the earliest possible shutdown date.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "ai-models",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "gemini-3.1-flash-tts-preview shutdown",
        "identifier": "pkg:generic/gemini-api/gemini-3.1-flash-tts-preview"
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
      "@id": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-3.1-flash-tts-preview.shutdown.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/gemini-api/gemini-3.1-flash-tts-preview?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-01-30. Affected versions: vers:lexicographic/gemini-3.1-flash-tts-preview. Source: Gemini API deprecations (https://aistudio.google.com/docs/deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/gemini-api/gemini-3.1-flash-tts-preview?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "gemini-3.8-flash-tts or gemini-3.8-flash-lite-tts"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/gemini-api/gemini-3.1-flash-tts-preview?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/gemini-api/gemini-3.1-flash-tts-preview."
          }
        }
      ]
    }
  ]
}
</script>
