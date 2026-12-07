---
title: "avro-python3 is deprecated on PyPI — dates, impact, migration"
description: "PyPI lists avro-python3 1.10.2 as Development Status :: 7 - Inactive."
layout: doc
permalink: "/rules/python.package.avro-python3.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.avro-python3.deprecated.html"
image: "/assets/og/python.package.avro-python3.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.avro-python3.deprecated.json"
---

# avro-python3 is deprecated on PyPI

**Deprecated.** The source gives no day. Source: [avro-python3 on PyPI](https://pypi.org/project/avro-python3/).

Check a version:

```bash
offing check pkg:pypi/avro-python3
```

PyPI lists avro-python3 1.10.2 as Development Status :: 7 - Inactive.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/avro-python3` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `pypi-inactive` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.avro-python3.deprecated` |

## Sources

- [avro-python3 on PyPI](https://pypi.org/project/avro-python3/) (accessed 2026-12-05)
- [avro-python3 latest release metadata](https://pypi.org/pypi/avro-python3/json) (accessed 2026-12-05)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.avro-python3.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.avro-python3.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.avro-python3.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.avro-python3.deprecated.html",
      "headline": "avro-python3 is deprecated on PyPI — dates, impact, migration",
      "description": "PyPI lists avro-python3 1.10.2 as Development Status :: 7 - Inactive.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "avro-python3 is deprecated on PyPI",
        "identifier": "pkg:pypi/avro-python3"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "avro-python3 on PyPI",
          "url": "https://pypi.org/project/avro-python3/"
        },
        {
          "@type": "CreativeWork",
          "name": "avro-python3 latest release metadata",
          "url": "https://pypi.org/pypi/avro-python3/json"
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
      "@id": "https://velella.sh/offing/rules/python.package.avro-python3.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.avro-python3.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/avro-python3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:pypi/*. Source: avro-python3 on PyPI (https://pypi.org/project/avro-python3/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/avro-python3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/avro-python3."
          }
        }
      ]
    }
  ]
}
</script>
