---
title: "The lib2to3 module was removed in Python 3.13 — dates, impact, migration"
description: "Python 3.13 removed lib2to3, so importing it raises ModuleNotFoundError; use a maintained parser such as libcst or tree-sitter."
layout: doc
permalink: "/rules/python.module.lib2to3.removed.html"
canonical_url: "https://velella.sh/offing/rules/python.module.lib2to3.removed.html"
image: "/assets/og/python.module.lib2to3.removed.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.module.lib2to3.removed.json"
---

# The lib2to3 module was removed in Python 3.13

**Removed** as of 2024-10-07. Replacement: LibCST or parso. Source: [What's New in Python 3.13](https://docs.python.org/3/whatsnew/3.13.html).

Check a version:

```bash
offing check pkg:github/python/cpython
```

Python 3.13 removed lib2to3, so importing it raises ModuleNotFoundError; use a maintained parser such as libcst or tree-sitter.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `python` |
| Component | `pkg:github/python/cpython` |
| Affected versions | `vers:pypi/>=3.13` |
| Date from the source | 2024-10-07 |
| Replacement | LibCST or parso |
| Evidence last seen | 2026-10-30 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.module.lib2to3.removed` |

## Sources

- [What's New in Python 3.13](https://docs.python.org/3/whatsnew/3.13.html) (accessed 2026-12-05)
- [What's New in Python 3.9](https://docs.python.org/3/whatsnew/3.9.html) (accessed 2026-12-05)
- [Python 3.12 2to3 and lib2to3 documentation](https://docs.python.org/3.12/library/2to3.html) (accessed 2026-12-05)
- [PEP 719 release schedule](https://peps.python.org/pep-0719/) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the behavior of the code unchanged; check the replacement's argument and return-value differences.

**Steps**

1. **Replace the lib2to3 import.** Replace each reported import of lib2to3 with libcst or tree-sitter.

**Verification**

- `python -W error::DeprecationWarning -m pytest`: Run the tests with deprecation warnings treated as errors when pytest is used.

## Detected by

The `python` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [The aifc module was removed in Python 3.13](python.module.aifc.removed.html)
- [The asynchat module was removed in Python 3.12](python.module.asynchat.removed.html)
- [The asyncore module was removed in Python 3.12](python.module.asyncore.removed.html)
- [The audioop module was removed in Python 3.13](python.module.audioop.removed.html)
- [The cgi module was removed in Python 3.13](python.module.cgi.removed.html)
- [The cgitb module was removed in Python 3.13](python.module.cgitb.removed.html)
- [The chunk module was removed in Python 3.13](python.module.chunk.removed.html)
- [The crypt module was removed in Python 3.13](python.module.crypt.removed.html)
- [The distutils module was removed in Python 3.12](python.module.distutils.removed.html)
- [The imghdr module was removed in Python 3.13](python.module.imghdr.removed.html)
- [The imp module was removed in Python 3.12](python.module.imp.removed.html)
- [The mailcap module was removed in Python 3.13](python.module.mailcap.removed.html)

### Same ecosystem

- [The msilib module was removed in Python 3.13](python.module.msilib.removed.html)
- [The nis module was removed in Python 3.13](python.module.nis.removed.html)
- [The nntplib module was removed in Python 3.13](python.module.nntplib.removed.html)
- [The ossaudiodev module was removed in Python 3.13](python.module.ossaudiodev.removed.html)
- [The pipes module was removed in Python 3.13](python.module.pipes.removed.html)
- [The smtpd module was removed in Python 3.12](python.module.smtpd.removed.html)
- [The sndhdr module was removed in Python 3.13](python.module.sndhdr.removed.html)
- [The spwd module was removed in Python 3.13](python.module.spwd.removed.html)


## Data

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.module.lib2to3.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.module.lib2to3.removed.html",
      "url": "https://velella.sh/offing/rules/python.module.lib2to3.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.module.lib2to3.removed.html",
      "headline": "The lib2to3 module was removed in Python 3.13 — dates, impact, migration",
      "description": "Python 3.13 removed lib2to3, so importing it raises ModuleNotFoundError; use a maintained parser such as libcst or tree-sitter.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "removed",
        "python",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The lib2to3 module was removed in Python 3.13",
        "identifier": "pkg:github/python/cpython"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "What's New in Python 3.13",
          "url": "https://docs.python.org/3/whatsnew/3.13.html"
        },
        {
          "@type": "CreativeWork",
          "name": "What's New in Python 3.9",
          "url": "https://docs.python.org/3/whatsnew/3.9.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Python 3.12 2to3 and lib2to3 documentation",
          "url": "https://docs.python.org/3.12/library/2to3.html"
        },
        {
          "@type": "CreativeWork",
          "name": "PEP 719 release schedule",
          "url": "https://peps.python.org/pep-0719/"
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
      "@id": "https://velella.sh/offing/rules/python.module.lib2to3.removed.html#faq",
      "url": "https://velella.sh/offing/rules/python.module.lib2to3.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-10-07. Affected versions: vers:pypi/>=3.13. Source: What's New in Python 3.13 (https://docs.python.org/3/whatsnew/3.13.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "LibCST or parso"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/python/cpython."
          }
        }
      ]
    }
  ]
}
</script>
