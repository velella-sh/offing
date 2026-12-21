---
title: "claude-mythos-preview deprecation — dates, impact, migration"
description: "The provider lists this model ID as deprecated."
layout: doc
permalink: "/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html"
canonical_url: "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html"
image: "/assets/og/ai-models.anthropic-api.claude-mythos-preview.deprecation.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.json"
---

# claude-mythos-preview deprecation

**Deprecated.** The source gives no day. Source: [Claude API model deprecations](https://platform.claude.com/docs/en/about-claude/model-deprecations.md).

Check a version:

```bash
offing check pkg:generic/anthropic-api/claude-mythos-preview
```

The provider lists this model ID as deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `ai-models` |
| Component | `pkg:generic/anthropic-api/claude-mythos-preview` |
| Affected versions | `vers:lexicographic/claude-mythos-preview` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@30, drafted by the `models-anthropic-api` importer |
| Review due | 2027-01-19 (30 days after the last review) |
| Rule ID | `ai-models.anthropic-api.claude-mythos-preview.deprecation` |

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

This page is generated from [`registry/ai-models.json`](https://github.com/velella-sh/offing/blob/main/registry/ai-models.json), rule `ai-models.anthropic-api.claude-mythos-preview.deprecation`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html",
      "url": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html",
      "headline": "claude-mythos-preview deprecation — dates, impact, migration",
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
        "name": "claude-mythos-preview deprecation",
        "identifier": "pkg:generic/anthropic-api/claude-mythos-preview"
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
      "@id": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html#faq",
      "url": "https://velella.sh/offing/rules/ai-models.anthropic-api.claude-mythos-preview.deprecation.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/anthropic-api/claude-mythos-preview?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:lexicographic/claude-mythos-preview. Source: Claude API model deprecations (https://platform.claude.com/docs/en/about-claude/model-deprecations.md)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/anthropic-api/claude-mythos-preview?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/anthropic-api/claude-mythos-preview."
          }
        }
      ]
    }
  ]
}
</script>
