---
title: "apify-shared is deprecated on PyPI — dates, impact, migration"
description: "DEPRECATED - Tools and constants shared across Apify projects."
layout: doc
permalink: "/rules/python.package.apify-shared.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.apify-shared.deprecated.html"
image: "/assets/og/python.package.apify-shared.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.apify-shared.deprecated.json"
---

# apify-shared is deprecated on PyPI

**Deprecated.** The source gives no day. Source: [apify-shared latest release metadata](https://pypi.org/pypi/apify-shared/json).

Check a version:

```bash
offing check pkg:pypi/apify-shared
```

DEPRECATED - Tools and constants shared across Apify projects.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/apify-shared` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `pypi-inactive` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.apify-shared.deprecated` |

## Sources

- [apify-shared latest release metadata](https://pypi.org/pypi/apify-shared/json) (accessed 2026-12-05)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.apify-shared.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.apify-shared.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.apify-shared.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.apify-shared.deprecated.html",
      "headline": "apify-shared is deprecated on PyPI — dates, impact, migration",
      "description": "DEPRECATED - Tools and constants shared across Apify projects.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "apify-shared is deprecated on PyPI",
        "identifier": "pkg:pypi/apify-shared"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "apify-shared latest release metadata",
          "url": "https://pypi.org/pypi/apify-shared/json"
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
      "@id": "https://velella.sh/offing/rules/python.package.apify-shared.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.apify-shared.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/apify-shared?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:pypi/*. Source: apify-shared latest release metadata (https://pypi.org/pypi/apify-shared/json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/apify-shared?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/apify-shared."
          }
        }
      ]
    }
  ]
}
</script>
