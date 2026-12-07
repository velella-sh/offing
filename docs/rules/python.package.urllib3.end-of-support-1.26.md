---
title: "urllib3 1.26 is no longer maintained — dates, impact, migration"
description: "The maintainers state that the urllib3 1.26.x release series is no longer maintained and will receive no new features or fixes."
layout: doc
permalink: "/rules/python.package.urllib3.end-of-support-1.26.html"
canonical_url: "https://velella.sh/offing/rules/python.package.urllib3.end-of-support-1.26.html"
image: "/assets/og/python.package.urllib3.end-of-support-1.26.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.package.urllib3.end-of-support-1.26.json"
---

# urllib3 1.26 is no longer maintained

**End of support.** The source gives no day. Replacement: urllib3 2.x. Source: [urllib3 v2 Migration Guide: Sunsetting urllib3 1.26.x](https://urllib3.readthedocs.io/en/stable/v2-migration-guide.html#sunsetting-urllib3-1-26-x).

Check a version:

```bash
offing check pkg:pypi/urllib3
```

The maintainers state that the urllib3 1.26.x release series is no longer maintained and will receive no new features or fixes.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `python` |
| Component | `pkg:pypi/urllib3` |
| Affected versions | `vers:pypi/>=1.26\|<1.27.dev0` |
| Date from the source | The source gives no day |
| Replacement | urllib3 2.x |
| Replacement requires | Python 3.10 or newer |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by codex-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.package.urllib3.end-of-support-1.26` |

## Sources

- [urllib3 v2 Migration Guide: Sunsetting urllib3 1.26.x](https://urllib3.readthedocs.io/en/stable/v2-migration-guide.html#sunsetting-urllib3-1-26-x) (accessed 2026-12-06)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.urllib3.end-of-support-1.26`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.urllib3.end-of-support-1.26.html",
      "url": "https://velella.sh/offing/rules/python.package.urllib3.end-of-support-1.26.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.urllib3.end-of-support-1.26.html",
      "headline": "urllib3 1.26 is no longer maintained — dates, impact, migration",
      "description": "The maintainers state that the urllib3 1.26.x release series is no longer maintained and will receive no new features or fixes.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "python",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "urllib3 1.26 is no longer maintained",
        "identifier": "pkg:pypi/urllib3"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "urllib3 v2 Migration Guide: Sunsetting urllib3 1.26.x",
          "url": "https://urllib3.readthedocs.io/en/stable/v2-migration-guide.html#sunsetting-urllib3-1-26-x"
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
      "@id": "https://velella.sh/offing/rules/python.package.urllib3.end-of-support-1.26.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.urllib3.end-of-support-1.26.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/urllib3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:pypi/>=1.26|\u003c1.27.dev0. Source: urllib3 v2 Migration Guide: Sunsetting urllib3 1.26.x (https://urllib3.readthedocs.io/en/stable/v2-migration-guide.html#sunsetting-urllib3-1-26-x)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/urllib3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "urllib3 2.x"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/urllib3?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/urllib3."
          }
        }
      ]
    }
  ]
}
</script>
