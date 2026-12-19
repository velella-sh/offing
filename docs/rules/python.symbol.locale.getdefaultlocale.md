---
title: "locale.getdefaultlocale is deprecated — dates, impact, migration"
description: "Python 3.11 deprecates locale.getdefaultlocale(), to be removed in Python 3.15."
layout: doc
permalink: "/rules/python.symbol.locale.getdefaultlocale.html"
canonical_url: "https://velella.sh/offing/rules/python.symbol.locale.getdefaultlocale.html"
image: "/assets/og/python.symbol.locale.getdefaultlocale.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.symbol.locale.getdefaultlocale.json"
---

# locale.getdefaultlocale is deprecated

**Deprecated** as of 2022-10-24. Replacement: locale.setlocale(), locale.getpreferredencoding(False), or locale.getlocale(). Source: [What's New in Python 3.11](https://docs.python.org/3/whatsnew/3.11.html).

Check a version:

```bash
offing check pkg:github/python/cpython
```

Python 3.11 deprecates locale.getdefaultlocale(), to be removed in Python 3.15.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `python` |
| Component | `pkg:github/python/cpython` |
| Affected versions | `vers:pypi/>=3.11` |
| Date from the source | 2022-10-24 |
| Replacement | locale.setlocale(), locale.getpreferredencoding(False), or locale.getlocale() |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.symbol.locale.getdefaultlocale` |

## Sources

- [What's New in Python 3.11](https://docs.python.org/3/whatsnew/3.11.html) (accessed 2026-12-06)
- [PEP 664 release schedule](https://peps.python.org/pep-0664/) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the behavior of the call unchanged; check the replacement's argument and return-type differences.

**Steps**

1. **Use the locale API.** Use locale.getlocale() for the current locale and locale.getpreferredencoding(False) for the encoding.

**Verification**

- `python -W error::DeprecationWarning -m pytest`: Run the tests with deprecation warnings as errors when pytest is used.

## Detected by

The `python` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [ast.Num, Str, Bytes, NameConstant and Ellipsis are deprecated](python.symbol.ast.constant-nodes.html)
- [asyncio child watcher functions are deprecated](python.symbol.asyncio.child-watcher.html)
- [asyncio.get_event_loop warns when it has to create a loop](python.symbol.asyncio.get-event-loop.html)
- [Configparser.SafeConfigParser has been removed](python.symbol.configparser.safeconfigparser.html)
- [Ctypes.SetPointerType is deprecated](python.symbol.ctypes.setpointertype.html)
- [datetime.utcfromtimestamp is deprecated](python.symbol.datetime.utcfromtimestamp.html)
- [datetime.utcnow is deprecated](python.symbol.datetime.utcnow.html)
- [Glob.glob0 and glob.glob1 are deprecated](python.symbol.glob.glob0.html)
- [Http.server.CGIHTTPRequestHandler is deprecated](python.symbol.http.server.cgihttprequesthandler.html)
- [Imp.cache_from_source has been removed](python.symbol.imp.cache-from-source.html)
- [Imp.find_module has been removed](python.symbol.imp.find-module.html)
- [Imp.get_magic has been removed](python.symbol.imp.get-magic.html)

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.symbol.locale.getdefaultlocale`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.symbol.locale.getdefaultlocale.html",
      "url": "https://velella.sh/offing/rules/python.symbol.locale.getdefaultlocale.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.symbol.locale.getdefaultlocale.html",
      "headline": "locale.getdefaultlocale is deprecated — dates, impact, migration",
      "description": "Python 3.11 deprecates locale.getdefaultlocale(), to be removed in Python 3.15.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "python",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "locale.getdefaultlocale is deprecated",
        "identifier": "pkg:github/python/cpython"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "What's New in Python 3.11",
          "url": "https://docs.python.org/3/whatsnew/3.11.html"
        },
        {
          "@type": "CreativeWork",
          "name": "PEP 664 release schedule",
          "url": "https://peps.python.org/pep-0664/"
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
      "@id": "https://velella.sh/offing/rules/python.symbol.locale.getdefaultlocale.html#faq",
      "url": "https://velella.sh/offing/rules/python.symbol.locale.getdefaultlocale.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2022-10-24. Affected versions: vers:pypi/>=3.11. Source: What's New in Python 3.11 (https://docs.python.org/3/whatsnew/3.11.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "locale.setlocale(), locale.getpreferredencoding(False), or locale.getlocale()"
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
