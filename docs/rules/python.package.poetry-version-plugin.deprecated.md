---
title: "poetry-version-plugin is deprecated — dates, impact, migration"
description: "The maintainer states that poetry-version-plugin is deprecated and recommends migrating to other project and versioning tools."
layout: doc
permalink: "/rules/python.package.poetry-version-plugin.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.poetry-version-plugin.deprecated.html"
image: "/assets/og/python.package.poetry-version-plugin.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.package.poetry-version-plugin.deprecated.json"
---

# poetry-version-plugin is deprecated

**Deprecated** as of 2024-09-08. Replacement: uv, PDM, Hatch, or poetry-dynamic-versioning. Source: [poetry-version-plugin deprecation notice](https://pypi.org/project/poetry-version-plugin/).

Check a version:

```bash
offing check pkg:pypi/poetry-version-plugin
```

The maintainer states that poetry-version-plugin is deprecated and recommends migrating to other project and versioning tools.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/poetry-version-plugin` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2024-09-08 |
| Replacement | uv, PDM, Hatch, or poetry-dynamic-versioning |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.package.poetry-version-plugin.deprecated` |

## Sources

- [poetry-version-plugin deprecation notice](https://pypi.org/project/poetry-version-plugin/) (accessed 2026-12-06)
- [Published 0.2.1 deprecation notice](https://pypi.org/project/poetry-version-plugin/0.2.1/) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve the version source, tag format, source-tree state, built metadata, editable installs, and release automation.

**Steps**

1. **Replace dynamic versioning.** Choose a maintained versioning workflow, migrate Poetry configuration and release jobs, and remove poetry-version-plugin.

**Verification**

- `python -m build`: Build distributions and inspect their resolved versions.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.poetry-version-plugin.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.poetry-version-plugin.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.poetry-version-plugin.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.poetry-version-plugin.deprecated.html",
      "headline": "poetry-version-plugin is deprecated — dates, impact, migration",
      "description": "The maintainer states that poetry-version-plugin is deprecated and recommends migrating to other project and versioning tools.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "poetry-version-plugin is deprecated",
        "identifier": "pkg:pypi/poetry-version-plugin"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "poetry-version-plugin deprecation notice",
          "url": "https://pypi.org/project/poetry-version-plugin/"
        },
        {
          "@type": "CreativeWork",
          "name": "Published 0.2.1 deprecation notice",
          "url": "https://pypi.org/project/poetry-version-plugin/0.2.1/"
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
      "@id": "https://velella.sh/offing/rules/python.package.poetry-version-plugin.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.poetry-version-plugin.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/poetry-version-plugin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2024-09-08. Affected versions: vers:pypi/*. Source: poetry-version-plugin deprecation notice (https://pypi.org/project/poetry-version-plugin/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/poetry-version-plugin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "uv, PDM, Hatch, or poetry-dynamic-versioning"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/poetry-version-plugin?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/poetry-version-plugin."
          }
        }
      ]
    }
  ]
}
</script>
