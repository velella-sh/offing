---
title: "pep8 was renamed to pycodestyle — dates, impact, migration"
description: "The maintainers renamed the pep8 project to pycodestyle to reduce confusion."
layout: doc
permalink: "/rules/python.package.pep8.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.pep8.deprecated.html"
image: "/assets/og/python.package.pep8.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.pep8.deprecated.json"
---

# pep8 was renamed to pycodestyle

**Deprecated** as of 2017-10-24. Replacement: pycodestyle. Source: [pycodestyle rename notice](https://pypi.org/project/pycodestyle/).

Check a version:

```bash
offing check pkg:pypi/pep8
```

The maintainers renamed the pep8 project to pycodestyle to reduce confusion.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/pep8` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2017-10-24 |
| Replacement | pycodestyle |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.pep8.deprecated` |

## Sources

- [pycodestyle rename notice](https://pypi.org/project/pycodestyle/) (accessed 2026-10-16)
- [PyCQA: the final pep8 release and rename warning](https://github.com/PyCQA/pycodestyle/releases/tag/1.7.1) (accessed 2026-12-05)
- [PyPI release metadata: pep8 1.7.1](https://pypi.org/pypi/pep8/1.7.1/json) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve selected checks, ignore lists, file exclusions, maximum line length, and CI failure behavior.

**Steps**

1. **Replace pep8 with pycodestyle.** Replace the dependency, commands, imports, and configuration section name with pycodestyle equivalents.
2. **Compare style results.** Run both configurations on the same source tree and review any changed diagnostics before removing pep8.

**Verification**

- `python -m pycodestyle .`: Run the replacement style checker with project configuration.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.pep8.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.pep8.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.pep8.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.pep8.deprecated.html",
      "headline": "pep8 was renamed to pycodestyle — dates, impact, migration",
      "description": "The maintainers renamed the pep8 project to pycodestyle to reduce confusion.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "pep8 was renamed to pycodestyle",
        "identifier": "pkg:pypi/pep8"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "pycodestyle rename notice",
          "url": "https://pypi.org/project/pycodestyle/"
        },
        {
          "@type": "CreativeWork",
          "name": "PyCQA: the final pep8 release and rename warning",
          "url": "https://github.com/PyCQA/pycodestyle/releases/tag/1.7.1"
        },
        {
          "@type": "CreativeWork",
          "name": "PyPI release metadata: pep8 1.7.1",
          "url": "https://pypi.org/pypi/pep8/1.7.1/json"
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
      "@id": "https://velella.sh/offing/rules/python.package.pep8.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.pep8.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/pep8?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2017-10-24. Affected versions: vers:pypi/*. Source: pycodestyle rename notice (https://pypi.org/project/pycodestyle/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/pep8?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "pycodestyle"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/pep8?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/pep8."
          }
        }
      ]
    }
  ]
}
</script>
