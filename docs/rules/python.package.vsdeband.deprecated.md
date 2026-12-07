---
title: "vsdeband is deprecated — dates, impact, migration"
description: "The maintainer marks vsdeband as deprecated and directs users to the vsjetpack package."
layout: doc
permalink: "/rules/python.package.vsdeband.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/python.package.vsdeband.deprecated.html"
image: "/assets/og/python.package.vsdeband.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/python.package.vsdeband.deprecated.json"
---

# vsdeband is deprecated

**Deprecated** as of 2025-02-13. Replacement: vsjetpack. Source: [vsdeband deprecation notice](https://pypi.org/project/vsdeband/).

Check a version:

```bash
offing check pkg:pypi/vsdeband
```

The maintainer marks vsdeband as deprecated and directs users to the vsjetpack package.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `python` |
| Component | `pkg:pypi/vsdeband` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2025-02-13 |
| Replacement | vsjetpack |
| Evidence last seen | 2026-10-16 |
| Reviewed | 2026-12-05 by codex-agent |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `python.package.vsdeband.deprecated` |

## Sources

- [vsdeband deprecation notice](https://pypi.org/project/vsdeband/) (accessed 2026-12-05)
- [Published 1.3.2 deprecation notice](https://github.com/Jaded-Encoding-Thaumaturgy/vs-deband/blob/f30601e38c9543080fc938ac613ff2de1c82d866/README.md) (accessed 2026-12-05)

## Migration

**Constraints**

- Preserve filter selection, thresholds, planes, grain behavior, frame formats, and rendered video output.

**Steps**

1. **Replace vsdeband.** Replace the dependency and translate vsdeband imports and filter calls to their vsjetpack equivalents.
2. **Compare rendered output.** Render representative clips and compare frame properties and visual output around gradients and motion.

**Verification**

- `python -m pytest`: Run video-processing and repository tests when defined.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.vsdeband.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.vsdeband.deprecated.html",
      "url": "https://velella.sh/offing/rules/python.package.vsdeband.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.vsdeband.deprecated.html",
      "headline": "vsdeband is deprecated — dates, impact, migration",
      "description": "The maintainer marks vsdeband as deprecated and directs users to the vsjetpack package.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "python",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "vsdeband is deprecated",
        "identifier": "pkg:pypi/vsdeband"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "vsdeband deprecation notice",
          "url": "https://pypi.org/project/vsdeband/"
        },
        {
          "@type": "CreativeWork",
          "name": "Published 1.3.2 deprecation notice",
          "url": "https://github.com/Jaded-Encoding-Thaumaturgy/vs-deband/blob/f30601e38c9543080fc938ac613ff2de1c82d866/README.md"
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
      "@id": "https://velella.sh/offing/rules/python.package.vsdeband.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.vsdeband.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/vsdeband?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2025-02-13. Affected versions: vers:pypi/*. Source: vsdeband deprecation notice (https://pypi.org/project/vsdeband/)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/vsdeband?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "vsjetpack"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/vsdeband?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/vsdeband."
          }
        }
      ]
    }
  ]
}
</script>
