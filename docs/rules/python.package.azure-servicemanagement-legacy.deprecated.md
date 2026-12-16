---
title: "azure-servicemanagement-legacy is deprecated on PyPI — dates, impact, migration"
description: "PyPI lists azure-servicemanagement-legacy 0.20.8 as Development Status :: 7 - Inactive."
layout: doc
permalink: "/rules/python.package.azure-servicemanagement-legacy.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.azure-servicemanagement-legacy.deprecated.html"
image: "/assets/og/python.package.azure-servicemanagement-legacy.deprecated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/python.package.azure-servicemanagement-legacy.deprecated.json"
---

# azure-servicemanagement-legacy is deprecated on PyPI

**Deprecated.** The source gives no day. Source: [azure-servicemanagement-legacy official PyPI package metadata](https://pypi.org/pypi/azure-servicemanagement-legacy/json).

Check a version:

```bash
offing check pkg:pypi/azure-servicemanagement-legacy
```

PyPI lists azure-servicemanagement-legacy 0.20.8 as Development Status :: 7 - Inactive.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/azure-servicemanagement-legacy` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-09 by ebb-gates@8, drafted by the `pypi-inactive` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `python.package.azure-servicemanagement-legacy.deprecated` |

## Sources

- [azure-servicemanagement-legacy official PyPI package metadata](https://pypi.org/pypi/azure-servicemanagement-legacy/json) (accessed 2026-12-09)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.azure-servicemanagement-legacy.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.azure-servicemanagement-legacy.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.azure-servicemanagement-legacy.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.azure-servicemanagement-legacy.deprecated.html",
      "headline": "azure-servicemanagement-legacy is deprecated on PyPI — dates, impact, migration",
      "description": "PyPI lists azure-servicemanagement-legacy 0.20.8 as Development Status :: 7 - Inactive.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "azure-servicemanagement-legacy is deprecated on PyPI",
        "identifier": "pkg:pypi/azure-servicemanagement-legacy"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "azure-servicemanagement-legacy official PyPI package metadata",
          "url": "https://pypi.org/pypi/azure-servicemanagement-legacy/json"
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
      "@id": "https://velella.sh/offing/rules/python.package.azure-servicemanagement-legacy.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.azure-servicemanagement-legacy.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/azure-servicemanagement-legacy?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:pypi/*. Source: azure-servicemanagement-legacy official PyPI package metadata (https://pypi.org/pypi/azure-servicemanagement-legacy/json)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/azure-servicemanagement-legacy?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/azure-servicemanagement-legacy."
          }
        }
      ]
    }
  ]
}
</script>
