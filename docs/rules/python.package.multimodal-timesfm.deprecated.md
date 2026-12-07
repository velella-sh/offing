---
title: "multimodal-timesfm is no longer maintained — dates, impact, migration"
description: "The maintainer states that multimodal-timesfm was renamed and is no longer maintained under that name."
layout: doc
permalink: "/rules/python.package.multimodal-timesfm.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.multimodal-timesfm.deprecated.html"
image: "/assets/og/python.package.multimodal-timesfm.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.multimodal-timesfm.deprecated.json"
---

# multimodal-timesfm is no longer maintained

**Deprecated** as of 2026-03-18. Replacement: tsfmx. Source: [multimodal-timesfm rename notice](https://pypi.org/project/multimodal-timesfm/).

Check a version:

```bash
offing check pkg:pypi/multimodal-timesfm
```

The maintainer states that multimodal-timesfm was renamed and is no longer maintained under that name.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/multimodal-timesfm` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2026-03-18 |
| Replacement | tsfmx |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.multimodal-timesfm.deprecated` |

## Sources

- [multimodal-timesfm rename notice](https://pypi.org/project/multimodal-timesfm/) (accessed 2026-12-05)
- [Published 0.6.1 deprecation notice](https://github.com/himura467/tsfmx/blob/950a8fed1a27864d233e0412d491de7f997eba9c/README.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve model identifiers, checkpoints, preprocessing, forecast horizons, covariates, device selection, and output shapes.

**Steps**

1. **Replace multimodal-timesfm.** Replace the distribution and translate imports, model loading, and forecast calls to tsfmx.
2. **Compare forecast behavior.** Run pinned fixtures through both packages and compare shapes, missing-value handling, and forecast tolerances.

**Verification**

- `python -m pytest`: Run forecasting and repository tests when defined.

## Detected by

The `python` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [The aifc module was removed in Python 3.13](python.module.aifc.removed.html)
- [The asynchat module was removed in Python 3.12](python.module.asynchat.removed.html)
- [The asyncore module was removed in Python 3.12](python.module.asyncore.removed.html)
- [The audioop module was removed in Python 3.13](python.module.audioop.removed.html)
- [The cgi module was removed in Python 3.13](python.module.cgi.removed.html)
- [The cgitb module was removed in Python 3.13](python.module.cgitb.removed.html)
- [The chunk module was removed in Python 3.13](python.module.chunk.removed.html)
- [The crypt module was removed in Python 3.13](python.module.crypt.removed.html)


## Data

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.multimodal-timesfm.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.multimodal-timesfm.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.multimodal-timesfm.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.multimodal-timesfm.deprecated.html",
      "headline": "multimodal-timesfm is no longer maintained — dates, impact, migration",
      "description": "The maintainer states that multimodal-timesfm was renamed and is no longer maintained under that name.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "multimodal-timesfm is no longer maintained",
        "identifier": "pkg:pypi/multimodal-timesfm"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "multimodal-timesfm rename notice",
          "url": "https://pypi.org/project/multimodal-timesfm/"
        },
        {
          "@type": "CreativeWork",
          "name": "Published 0.6.1 deprecation notice",
          "url": "https://github.com/himura467/tsfmx/blob/950a8fed1a27864d233e0412d491de7f997eba9c/README.md"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/python.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/python.package.multimodal-timesfm.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.multimodal-timesfm.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/multimodal-timesfm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2026-03-18. Affected versions: vers:pypi/*. Source: multimodal-timesfm rename notice (https://pypi.org/project/multimodal-timesfm/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/multimodal-timesfm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "tsfmx"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/multimodal-timesfm?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/multimodal-timesfm."
          }
        }
      ]
    }
  ]
}
</script>
