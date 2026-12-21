---
title: "gemini-2.5-pro deprecation — dates, impact, migration"
description: "The provider lists this model ID as deprecated."
layout: doc
permalink: "/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html"
image: "/assets/og/ai-models.gemini-api.gemini-2.5-pro.deprecation.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.json"
---

# gemini-2.5-pro deprecation

**Deprecated.** The source gives no day. Replacement: gemini-3.8-flash. Source: [Gemini API deprecations](https://aistudio.google.com/docs/deprecations.md).

Check a version:

```bash
offing check pkg:generic/gemini-api/gemini-2.5-pro
```

The provider lists this model ID as deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/gemini-api/gemini-2.5-pro` |
| Affected versions | `vers:lexicographic/gemini-2.5-pro` |
| Date from the source | The source gives no day |
| Replacement | gemini-3.8-flash |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-gemini-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.gemini-api.gemini-2.5-pro.deprecation` |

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

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.gemini-api.gemini-2.5-pro.deprecation`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html",
      "url": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html",
      "headline": "gemini-2.5-pro deprecation — dates, impact, migration",
      "description": "The provider lists this model ID as deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "deprecated",
        "ai-models",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "gemini-2.5-pro deprecation",
        "identifier": "pkg:generic/gemini-api/gemini-2.5-pro"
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
      "@id": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.gemini-api.gemini-2.5-pro.deprecation.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/gemini-api/gemini-2.5-pro?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:lexicographic/gemini-2.5-pro. Source: Gemini API deprecations (https://aistudio.google.com/docs/deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/gemini-api/gemini-2.5-pro?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "gemini-3.8-flash"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/gemini-api/gemini-2.5-pro?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/gemini-api/gemini-2.5-pro."
          }
        }
      ]
    }
  ]
}
</script>
