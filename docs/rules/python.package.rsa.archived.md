---
title: "rsa is archived on PyPI — dates, impact, migration"
description: "PyPI marks rsa as archived: the project does not expect to be updated in the future."
layout: doc
permalink: "/rules/python.package.rsa.archived.html"
canonical_url: "https://velella.sh/offing/rules/python.package.rsa.archived.html"
image: "/assets/og/python.package.rsa.archived.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.rsa.archived.json"
---

# rsa is archived on PyPI

**End of life.** The source gives no day. Source: [rsa on PyPI](https://pypi.org/project/rsa/).

Check a version:

```bash
offing check pkg:pypi/rsa
```

PyPI marks rsa as archived: the project does not expect to be updated in the future.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/rsa` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `pypi-status` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.rsa.archived` |

## Sources

- [rsa on PyPI](https://pypi.org/project/rsa/) (accessed 2026-12-05)
- [rsa project status (PyPI Simple API)](https://pypi.org/simple/rsa/) (accessed 2026-12-05)
- [Project status markers (PEP 792)](https://packaging.python.org/en/latest/specifications/project-status-markers/) (accessed 2026-12-05)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.rsa.archived`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.rsa.archived.html",
      "url": "https://velella.sh/offing/rules/python.package.rsa.archived.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.rsa.archived.html",
      "headline": "rsa is archived on PyPI — dates, impact, migration",
      "description": "PyPI marks rsa as archived: the project does not expect to be updated in the future.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "rsa is archived on PyPI",
        "identifier": "pkg:pypi/rsa"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "rsa on PyPI",
          "url": "https://pypi.org/project/rsa/"
        },
        {
          "@type": "CreativeWork",
          "name": "rsa project status (PyPI Simple API)",
          "url": "https://pypi.org/simple/rsa/"
        },
        {
          "@type": "CreativeWork",
          "name": "Project status markers (PEP 792)",
          "url": "https://packaging.python.org/en/latest/specifications/project-status-markers/"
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
      "@id": "https://velella.sh/offing/rules/python.package.rsa.archived.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.rsa.archived.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/rsa?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:pypi/*. Source: rsa on PyPI (https://pypi.org/project/rsa/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/rsa?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/rsa."
          }
        }
      ]
    }
  ]
}
</script>
