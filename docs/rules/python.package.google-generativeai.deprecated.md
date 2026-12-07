---
title: "google-generativeai is deprecated on PyPI — dates, impact, migration"
description: "PyPI lists google-generativeai 0.8.6 as Development Status :: 7 - Inactive."
layout: doc
permalink: "/rules/python.package.google-generativeai.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.google-generativeai.deprecated.html"
image: "/assets/og/python.package.google-generativeai.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.google-generativeai.deprecated.json"
---

# google-generativeai is deprecated on PyPI

**Deprecated.** The source gives no day. Source: [google-generativeai on PyPI](https://pypi.org/project/google-generativeai/).

Check a version:

```bash
offing check pkg:pypi/google-generativeai
```

PyPI lists google-generativeai 0.8.6 as Development Status :: 7 - Inactive.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/google-generativeai` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `pypi-inactive` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.google-generativeai.deprecated` |

## Sources

- [google-generativeai on PyPI](https://pypi.org/project/google-generativeai/) (accessed 2026-12-05)
- [google-generativeai latest release metadata](https://pypi.org/pypi/google-generativeai/json) (accessed 2026-12-05)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.google-generativeai.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.google-generativeai.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.google-generativeai.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.google-generativeai.deprecated.html",
      "headline": "google-generativeai is deprecated on PyPI — dates, impact, migration",
      "description": "PyPI lists google-generativeai 0.8.6 as Development Status :: 7 - Inactive.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "google-generativeai is deprecated on PyPI",
        "identifier": "pkg:pypi/google-generativeai"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "google-generativeai on PyPI",
          "url": "https://pypi.org/project/google-generativeai/"
        },
        {
          "@type": "CreativeWork",
          "name": "google-generativeai latest release metadata",
          "url": "https://pypi.org/pypi/google-generativeai/json"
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
      "@id": "https://velella.sh/offing/rules/python.package.google-generativeai.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.google-generativeai.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/google-generativeai?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:pypi/*. Source: google-generativeai on PyPI (https://pypi.org/project/google-generativeai/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/google-generativeai?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/google-generativeai."
          }
        }
      ]
    }
  ]
}
</script>
