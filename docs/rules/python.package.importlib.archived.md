---
title: "importlib is archived on PyPI — dates, impact, migration"
description: "PyPI marks importlib as archived: the project does not expect to be updated in the future."
layout: doc
permalink: "/rules/python.package.importlib.archived.html"
canonical_url: "https://velella.sh/offing/rules/python.package.importlib.archived.html"
image: "/assets/og/python.package.importlib.archived.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/python.package.importlib.archived.json"
---

# importlib is archived on PyPI

**End of life.** The source gives no day. Source: [importlib project status (PyPI Simple API)](https://pypi.org/simple/importlib/).

Check a version:

```bash
offing check pkg:pypi/importlib
```

PyPI marks importlib as archived: the project does not expect to be updated in the future.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/importlib` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-09 |
| Reviewed | 2026-12-09 by ebb-gates@4, drafted by the `pypi-status` importer |
| Review due | 2027-12-09 (365 days after the last review) |
| Rule ID | `python.package.importlib.archived` |

## Sources

- [importlib project status (PyPI Simple API)](https://pypi.org/simple/importlib/) (accessed 2026-12-09)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.importlib.archived`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.importlib.archived.html",
      "url": "https://velella.sh/offing/rules/python.package.importlib.archived.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.importlib.archived.html",
      "headline": "importlib is archived on PyPI — dates, impact, migration",
      "description": "PyPI marks importlib as archived: the project does not expect to be updated in the future.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "end-of-life",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "importlib is archived on PyPI",
        "identifier": "pkg:pypi/importlib"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "importlib project status (PyPI Simple API)",
          "url": "https://pypi.org/simple/importlib/"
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
      "@id": "https://velella.sh/offing/rules/python.package.importlib.archived.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.importlib.archived.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/importlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:pypi/*. Source: importlib project status (PyPI Simple API) (https://pypi.org/simple/importlib/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/importlib?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/importlib."
          }
        }
      ]
    }
  ]
}
</script>
