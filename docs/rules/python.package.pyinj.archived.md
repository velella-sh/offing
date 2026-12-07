---
title: "pyinj is archived on PyPI — dates, impact, migration"
description: "PyPI marks pyinj as archived, and the maintainers state that the repository is no longer maintained."
layout: doc
permalink: "/rules/python.package.pyinj.archived.html"
canonical_url: "https://velella.sh/offing/rules/python.package.pyinj.archived.html"
image: "/assets/og/python.package.pyinj.archived.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.pyinj.archived.json"
---

# pyinj is archived on PyPI

**End of life** as of 2025-09-15. Replacement: injx. Source: [pyinj archival and migration notice](https://pypi.org/project/pyinj/).

Check a version:

```bash
offing check pkg:pypi/pyinj
```

PyPI marks pyinj as archived, and the maintainers state that the repository is no longer maintained.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/pyinj` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2025-09-15 |
| Replacement | injx |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.pyinj.archived` |

## Sources

- [pyinj archival and migration notice](https://pypi.org/project/pyinj/) (accessed 2026-12-05)
- [pyinj project status (PyPI Simple API)](https://pypi.org/simple/pyinj/) (accessed 2026-12-05)
- [Project status markers (PEP 792)](https://packaging.python.org/specifications/project-status-markers/) (accessed 2026-12-05)
- [Published 1.3.0 retirement notice](https://github.com/QriusGlobal/pyinj/blob/a8b4d9b8adaf3e5abe8df00f9b86befb3910c581/README.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve provider scopes, binding resolution, constructor injection, overrides, and application startup behavior.

**Steps**

1. **Replace pyinj with injx.** Replace the distribution and imports, then translate bindings and injection declarations to the injx API.
2. **Verify the injection graph.** Exercise application startup, nested dependencies, scopes, overrides, and missing-binding errors.

**Verification**

- `python -m pytest`: Run dependency-injection and repository tests.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.pyinj.archived`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.pyinj.archived.html",
      "url": "https://velella.sh/offing/rules/python.package.pyinj.archived.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.pyinj.archived.html",
      "headline": "pyinj is archived on PyPI — dates, impact, migration",
      "description": "PyPI marks pyinj as archived, and the maintainers state that the repository is no longer maintained.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "pyinj is archived on PyPI",
        "identifier": "pkg:pypi/pyinj"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "pyinj archival and migration notice",
          "url": "https://pypi.org/project/pyinj/"
        },
        {
          "@type": "CreativeWork",
          "name": "pyinj project status (PyPI Simple API)",
          "url": "https://pypi.org/simple/pyinj/"
        },
        {
          "@type": "CreativeWork",
          "name": "Project status markers (PEP 792)",
          "url": "https://packaging.python.org/specifications/project-status-markers/"
        },
        {
          "@type": "CreativeWork",
          "name": "Published 1.3.0 retirement notice",
          "url": "https://github.com/QriusGlobal/pyinj/blob/a8b4d9b8adaf3e5abe8df00f9b86befb3910c581/README.md"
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
      "@id": "https://velella.sh/offing/rules/python.package.pyinj.archived.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.pyinj.archived.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/pyinj?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2025-09-15. Affected versions: vers:pypi/*. Source: pyinj archival and migration notice (https://pypi.org/project/pyinj/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/pyinj?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "injx"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/pyinj?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/pyinj."
          }
        }
      ]
    }
  ]
}
</script>
