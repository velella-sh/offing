---
title: "Python 3.10 and older are end-of-life — dates, impact, migration"
description: "These Python release lines no longer receive security or bug fixes from the Python core team."
layout: doc
permalink: "/rules/python.runtime.eol-3.10-and-older.html"
canonical_url: "https://velella.sh/offing/rules/python.runtime.eol-3.10-and-older.html"
image: "/assets/og/python.runtime.eol-3.10-and-older.svg"
review_date: "2026-12-03"
last_modified_at: "2026-12-03"
json_twin: "/rules/python.runtime.eol-3.10-and-older.json"
---

# Python 3.10 and older are end-of-life

**End of life** as of 2026-10-01. Replacement: A supported Python release. Source: [Status of Python versions](https://devguide.python.org/versions/).

Check a version:

```bash
offing check pkg:github/python/cpython
```

These Python release lines no longer receive security or bug fixes from the Python core team.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `python` |
| Component | `pkg:github/python/cpython` |
| Affected versions | `vers:pypi/<3.11` |
| Date from the source | 2026-10-01 |
| Replacement | A supported Python release |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-03 by codex-agent, drafted by the `python-release-cycle` importer |
| Review due | 2027-12-03 (365 days after the last review) |
| Rule ID | `python.runtime.eol-3.10-and-older` |

## Sources

- [Status of Python versions](https://devguide.python.org/versions/) (accessed 2026-12-03)
- [Python release cycle (machine-readable)](https://peps.python.org/api/release-cycle.json) (accessed 2026-12-03)
- [PEP 619 — Python 3.10 release schedule](https://peps.python.org/pep-0619/) (accessed 2026-12-03)

## Migration

**Constraints**

- Keep project metadata, local version files, CI matrices, containers, and deployment runtimes on a mutually supported Python version.
- Confirm binary wheels and framework dependencies support the selected Python release.

**Steps**

1. **Update the Python requirement.** Raise the reported requires-python range or pinned runtime to a supported Python release.
2. **Align runtime surfaces.** Update matching version files, CI matrices, container images, and deployment configuration.

**Verification**

- `python --version`: Confirm the active Python runtime is supported.
- `python -m pytest`: Run the Python test suite on the target runtime.
- `python -m pip check`: Check installed dependency compatibility.

## Detected by

The `python` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Python 3.11 reaches end-of-life in October 2027](python.runtime.eol-3.11.html)
- [Python 3.12 reaches end-of-life in October 2028](python.runtime.eol-3.12.html)
- [Python 3.13 reaches end-of-life in October 2029](python.runtime.eol-3.13.html)
- [Python 3.14 reaches end-of-life in October 2030](python.runtime.eol-3.14.html)
- [Python 3.15 reaches end-of-life in October 2031](python.runtime.eol-3.15.html)
- [Python 3.16 reaches end-of-life in October 2032](python.runtime.eol-3.16.html)
- [Python 3.9 and older are end-of-life](python.runtime.eol-3.9-and-older.html)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.runtime.eol-3.10-and-older`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.runtime.eol-3.10-and-older.html",
      "url": "https://velella.sh/offing/rules/python.runtime.eol-3.10-and-older.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.runtime.eol-3.10-and-older.html",
      "headline": "Python 3.10 and older are end-of-life — dates, impact, migration",
      "description": "These Python release lines no longer receive security or bug fixes from the Python core team.",
      "inLanguage": "en",
      "dateModified": "2026-12-03",
      "keywords": [
        "end-of-life",
        "python",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Python 3.10 and older are end-of-life",
        "identifier": "pkg:github/python/cpython"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Status of Python versions",
          "url": "https://devguide.python.org/versions/"
        },
        {
          "@type": "CreativeWork",
          "name": "Python release cycle (machine-readable)",
          "url": "https://peps.python.org/api/release-cycle.json"
        },
        {
          "@type": "CreativeWork",
          "name": "PEP 619 — Python 3.10 release schedule",
          "url": "https://peps.python.org/pep-0619/"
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
      "@id": "https://velella.sh/offing/rules/python.runtime.eol-3.10-and-older.html#faq",
      "url": "https://velella.sh/offing/rules/python.runtime.eol-3.10-and-older.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2026-10-01. Affected versions: vers:pypi/\u003c3.11. Source: Status of Python versions (https://devguide.python.org/versions/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "A supported Python release"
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
