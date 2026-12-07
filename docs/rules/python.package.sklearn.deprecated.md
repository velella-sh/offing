---
title: "sklearn is deprecated on PyPI — dates, impact, migration"
description: "The sklearn maintainers state that the PyPI package is deprecated and that scikit-learn is the actual distribution name."
layout: doc
permalink: "/rules/python.package.sklearn.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.sklearn.deprecated.html"
image: "/assets/og/python.package.sklearn.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.package.sklearn.deprecated.json"
---

# sklearn is deprecated on PyPI

**Deprecated** as of 2022-11-07. Replacement: scikit-learn. Source: [sklearn deprecation notice](https://pypi.org/project/sklearn/).

Check a version:

```bash
offing check pkg:pypi/sklearn
```

The sklearn maintainers state that the PyPI package is deprecated and that scikit-learn is the actual distribution name.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `python` |
| Component | `pkg:pypi/sklearn` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2022-11-07 |
| Replacement | scikit-learn |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.package.sklearn.deprecated` |

## Sources

- [sklearn deprecation notice](https://pypi.org/project/sklearn/) (accessed 2026-12-06)
- [Published 0.0.post1 deprecation notice](https://pypi.org/project/sklearn/0.0.post1/) (accessed 2026-12-06)

## Migration

**Constraints**

- Keep Python imports as sklearn; only the distribution name used by installers and dependency metadata changes.

**Steps**

1. **Replace the distribution name.** Replace sklearn with scikit-learn in dependency declarations and installation commands without renaming sklearn imports.
2. **Refresh the environment.** Regenerate lock data and confirm the intended scikit-learn version resolves for every supported Python runtime.

**Verification**

- `python -m pip check`: Check the resolved scikit-learn environment.
- `python -m pytest`: Run model, preprocessing, and repository tests.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.sklearn.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.sklearn.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.sklearn.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.sklearn.deprecated.html",
      "headline": "sklearn is deprecated on PyPI — dates, impact, migration",
      "description": "The sklearn maintainers state that the PyPI package is deprecated and that scikit-learn is the actual distribution name.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "python",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "sklearn is deprecated on PyPI",
        "identifier": "pkg:pypi/sklearn"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "sklearn deprecation notice",
          "url": "https://pypi.org/project/sklearn/"
        },
        {
          "@type": "CreativeWork",
          "name": "Published 0.0.post1 deprecation notice",
          "url": "https://pypi.org/project/sklearn/0.0.post1/"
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
      "@id": "https://velella.sh/offing/rules/python.package.sklearn.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.sklearn.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/sklearn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2022-11-07. Affected versions: vers:pypi/*. Source: sklearn deprecation notice (https://pypi.org/project/sklearn/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/sklearn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "scikit-learn"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/sklearn?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/sklearn."
          }
        }
      ]
    }
  ]
}
</script>
