---
title: "botbuilder-schema is archived on PyPI — dates, impact, migration"
description: "PyPI marks botbuilder-schema as archived: the project does not expect to be updated in the future."
layout: doc
permalink: "/rules/python.package.botbuilder-schema.archived.html"
canonical_url: "https://velella.sh/offing/rules/python.package.botbuilder-schema.archived.html"
image: "/assets/og/python.package.botbuilder-schema.archived.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.botbuilder-schema.archived.json"
---

# botbuilder-schema is archived on PyPI

**End of life.** The source gives no day. Source: [botbuilder-schema project status (PyPI Simple API)](https://pypi.org/simple/botbuilder-schema/).

Check a version:

```bash
offing check pkg:pypi/botbuilder-schema
```

PyPI marks botbuilder-schema as archived: the project does not expect to be updated in the future.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/botbuilder-schema` |
| Affected versions | `vers:pypi/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `pypi-status` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.botbuilder-schema.archived` |

## Sources

- [botbuilder-schema project status (PyPI Simple API)](https://pypi.org/simple/botbuilder-schema/) (accessed 2026-12-05)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.botbuilder-schema.archived`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.botbuilder-schema.archived.html",
      "url": "https://velella.sh/offing/rules/python.package.botbuilder-schema.archived.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.botbuilder-schema.archived.html",
      "headline": "botbuilder-schema is archived on PyPI — dates, impact, migration",
      "description": "PyPI marks botbuilder-schema as archived: the project does not expect to be updated in the future.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "end-of-life",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "botbuilder-schema is archived on PyPI",
        "identifier": "pkg:pypi/botbuilder-schema"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "botbuilder-schema project status (PyPI Simple API)",
          "url": "https://pypi.org/simple/botbuilder-schema/"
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
      "@id": "https://velella.sh/offing/rules/python.package.botbuilder-schema.archived.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.botbuilder-schema.archived.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/botbuilder-schema?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:pypi/*. Source: botbuilder-schema project status (PyPI Simple API) (https://pypi.org/simple/botbuilder-schema/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/botbuilder-schema?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/botbuilder-schema."
          }
        }
      ]
    }
  ]
}
</script>
