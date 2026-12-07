---
title: "pytest-runner is deprecated — dates, impact, migration"
description: "The maintainer warns that pytest-runner depends on deprecated Setuptools features and can bypass pip security mechanisms."
layout: doc
permalink: "/rules/python.package.pytest-runner.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.pytest-runner.deprecated.html"
image: "/assets/og/python.package.pytest-runner.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.pytest-runner.deprecated.json"
---

# pytest-runner is deprecated

**Deprecated** as of 2019-10-26. Replacement: tox, nox, or direct pytest invocation. Source: [pytest-runner deprecation notice](https://pypi.org/project/pytest-runner/).

Check a version:

```bash
offing check pkg:pypi/pytest-runner
```

The maintainer warns that pytest-runner depends on deprecated Setuptools features and can bypass pip security mechanisms.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `python` |
| Component | `pkg:pypi/pytest-runner` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2019-10-26 |
| Replacement | tox, nox, or direct pytest invocation |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.pytest-runner.deprecated` |

## Sources

- [pytest-runner deprecation notice](https://pypi.org/project/pytest-runner/) (accessed 2026-12-05)
- [pytest-runner changelog: 5.2 project deprecation](https://github.com/pytest-dev/pytest-runner/blob/main/CHANGES.rst) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve test dependencies, pytest options, environment variables, supported Python versions, and CI exit behavior.

**Steps**

1. **Remove pytest-runner.** Remove pytest-runner from setup requirements and move test dependencies out of tests_require.
2. **Add an explicit test runner.** Configure tox, nox, or the existing environment manager to install test dependencies and invoke pytest directly.

**Verification**

- `python -m pytest`: Run the test suite without setup.py test or pytest-runner.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.pytest-runner.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.pytest-runner.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.pytest-runner.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.pytest-runner.deprecated.html",
      "headline": "pytest-runner is deprecated — dates, impact, migration",
      "description": "The maintainer warns that pytest-runner depends on deprecated Setuptools features and can bypass pip security mechanisms.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "pytest-runner is deprecated",
        "identifier": "pkg:pypi/pytest-runner"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "pytest-runner deprecation notice",
          "url": "https://pypi.org/project/pytest-runner/"
        },
        {
          "@type": "CreativeWork",
          "name": "pytest-runner changelog: 5.2 project deprecation",
          "url": "https://github.com/pytest-dev/pytest-runner/blob/main/CHANGES.rst"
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
      "@id": "https://velella.sh/offing/rules/python.package.pytest-runner.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.pytest-runner.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/pytest-runner?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2019-10-26. Affected versions: vers:pypi/*. Source: pytest-runner deprecation notice (https://pypi.org/project/pytest-runner/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/pytest-runner?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "tox, nox, or direct pytest invocation"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/pytest-runner?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/pytest-runner."
          }
        }
      ]
    }
  ]
}
</script>
