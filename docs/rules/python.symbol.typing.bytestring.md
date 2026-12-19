---
title: "Typing.ByteString is deprecated — dates, impact, migration"
description: "Python 3.9 deprecates typing.ByteString, to be removed in Python 3.17."
layout: doc
permalink: "/rules/python.symbol.typing.bytestring.html"
canonical_url: "https://velella.sh/offing/rules/python.symbol.typing.bytestring.html"
image: "/assets/og/python.symbol.typing.bytestring.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.symbol.typing.bytestring.json"
---

# Typing.ByteString is deprecated

**Deprecated** as of 2020-10-05. Replacement: collections.abc.Buffer, or an explicit union. Source: [Python deprecations: pending removal in 3.17](https://docs.python.org/3/deprecations/pending-removal-in-3.17.html).

Check a version:

```bash
offing check pkg:github/python/cpython
```

Python 3.9 deprecates typing.ByteString, to be removed in Python 3.17.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `python` |
| Component | `pkg:github/python/cpython` |
| Affected versions | `vers:pypi/>=3.9` |
| Date from the source | 2020-10-05 |
| Replacement | collections.abc.Buffer, or an explicit union |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.symbol.typing.bytestring` |

## Sources

- [Python deprecations: pending removal in 3.17](https://docs.python.org/3/deprecations/pending-removal-in-3.17.html) (accessed 2026-12-06)
- [CPython release entry confirms typing.ByteString deprecation and planned removal](https://github.com/python/cpython/blob/293b05c09b4f4bd169086e3924162104254c7766/Misc/NEWS.d/next/Library/2025-09-18-14-21-57.gh-issue-118803.2JPbto.rst) (accessed 2026-12-05)
- [Python 3.9 typing module](https://docs.python.org/3.9/library/typing.html) (accessed 2026-12-05)
- [PEP 596 release schedule](https://peps.python.org/pep-0596/) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the behavior of the code unchanged; check the replacement's argument and return-value differences.

**Steps**

1. **Replace the usage.** Replace each reported use of typing.ByteString with collections.abc.Buffer, or an explicit union.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.symbol.typing.bytestring`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.symbol.typing.bytestring.html",
      "url": "https://velella.sh/offing/rules/python.symbol.typing.bytestring.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.symbol.typing.bytestring.html",
      "headline": "Typing.ByteString is deprecated — dates, impact, migration",
      "description": "Python 3.9 deprecates typing.ByteString, to be removed in Python 3.17.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "python",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Typing.ByteString is deprecated",
        "identifier": "pkg:github/python/cpython"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Python deprecations: pending removal in 3.17",
          "url": "https://docs.python.org/3/deprecations/pending-removal-in-3.17.html"
        },
        {
          "@type": "CreativeWork",
          "name": "CPython release entry confirms typing.ByteString deprecation and planned removal",
          "url": "https://github.com/python/cpython/blob/293b05c09b4f4bd169086e3924162104254c7766/Misc/NEWS.d/next/Library/2025-09-18-14-21-57.gh-issue-118803.2JPbto.rst"
        },
        {
          "@type": "CreativeWork",
          "name": "Python 3.9 typing module",
          "url": "https://docs.python.org/3.9/library/typing.html"
        },
        {
          "@type": "CreativeWork",
          "name": "PEP 596 release schedule",
          "url": "https://peps.python.org/pep-0596/"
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
      "@id": "https://velella.sh/offing/rules/python.symbol.typing.bytestring.html#faq",
      "url": "https://velella.sh/offing/rules/python.symbol.typing.bytestring.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2020-10-05. Affected versions: vers:pypi/>=3.9. Source: Python deprecations: pending removal in 3.17 (https://docs.python.org/3/deprecations/pending-removal-in-3.17.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/python/cpython?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "collections.abc.Buffer, or an explicit union"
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
