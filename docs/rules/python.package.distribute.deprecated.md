---
title: "distribute is deprecated — dates, impact, migration"
description: "The project describes Distribute as a deprecated Setuptools fork whose code was merged back into Setuptools."
layout: doc
permalink: "/rules/python.package.distribute.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.distribute.deprecated.html"
image: "/assets/og/python.package.distribute.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.distribute.deprecated.json"
---

# distribute is deprecated

**Deprecated** as of 2013-07-05. Replacement: setuptools. Source: [Distribute deprecation notice](https://pypi.org/project/distribute/).

Check a version:

```bash
offing check pkg:pypi/distribute
```

The project describes Distribute as a deprecated Setuptools fork whose code was merged back into Setuptools.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `python` |
| Component | `pkg:pypi/distribute` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2013-07-05 |
| Replacement | setuptools |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.distribute.deprecated` |

## Sources

- [Distribute deprecation notice](https://pypi.org/project/distribute/) (accessed 2026-10-16)
- [Setuptools merge history](https://setuptools.pypa.io/en/latest/history.html) (accessed 2026-12-05)
- [PyPI Distribute 0.7.3](https://pypi.org/pypi/distribute/0.7.3/json) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve build backend behavior, package metadata, entry points, and supported installer environments.

**Steps**

1. **Replace Distribute.** Replace distribute requirements and bootstrap scripts with setuptools and remove distribute-specific installation logic.
2. **Verify package builds.** Build source and wheel distributions in a clean environment and inspect their metadata and entry points.

**Verification**

- `python -m pip check`: Check the packaging environment after replacement.
- `python -m pytest`: Run packaging and repository tests.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.distribute.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.distribute.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.distribute.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.distribute.deprecated.html",
      "headline": "distribute is deprecated — dates, impact, migration",
      "description": "The project describes Distribute as a deprecated Setuptools fork whose code was merged back into Setuptools.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "distribute is deprecated",
        "identifier": "pkg:pypi/distribute"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Distribute deprecation notice",
          "url": "https://pypi.org/project/distribute/"
        },
        {
          "@type": "CreativeWork",
          "name": "Setuptools merge history",
          "url": "https://setuptools.pypa.io/en/latest/history.html"
        },
        {
          "@type": "CreativeWork",
          "name": "PyPI Distribute 0.7.3",
          "url": "https://pypi.org/pypi/distribute/0.7.3/json"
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
      "@id": "https://velella.sh/offing/rules/python.package.distribute.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.distribute.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/distribute?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2013-07-05. Affected versions: vers:pypi/*. Source: Distribute deprecation notice (https://pypi.org/project/distribute/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/distribute?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "setuptools"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/distribute?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/distribute."
          }
        }
      ]
    }
  ]
}
</script>
