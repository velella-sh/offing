---
title: "PyCrypto is obsolete and vulnerable — dates, impact, migration"
description: "The archived project warns that PyCrypto 2.x is unmaintained, obsolete, and contains security vulnerabilities."
layout: doc
permalink: "/rules/python.package.pycrypto.obsolete.html"
canonical_url: "https://velella.sh/offing/rules/python.package.pycrypto.obsolete.html"
image: "/assets/og/python.package.pycrypto.obsolete.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/python.package.pycrypto.obsolete.json"
---

# PyCrypto is obsolete and vulnerable

**End of life** as of 2022-01-27. Replacement: pycryptodome or cryptography. Source: [Archived PyCrypto repository warning](https://github.com/pycrypto/pycrypto).

Check a version:

```bash
offing check pkg:pypi/pycrypto
```

The archived project warns that PyCrypto 2.x is unmaintained, obsolete, and contains security vulnerabilities.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | critical |
| Ecosystem | `python` |
| Component | `pkg:pypi/pycrypto` |
| Affected versions | `vers:pypi/*` |
| Date from the source | 2022-01-27 |
| Replacement | pycryptodome or cryptography |
| Evidence last seen | 2026-10-14 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `python.package.pycrypto.obsolete` |

## Sources

- [Archived PyCrypto repository warning](https://github.com/pycrypto/pycrypto) (accessed 2026-12-06)
- [PyCrypto project site](https://www.pycrypto.org/) (accessed 2026-12-06)

## Migration

**Constraints**

- Treat this as a security-sensitive migration: preserve algorithms, modes, key sizes, padding, nonces or IVs, authentication tags, and serialized ciphertext formats.
- Do not silently change cryptographic primitives or defaults without explicit compatibility and security review.

**Steps**

1. **Choose the maintained library.** Select pycryptodome for a closer Crypto namespace migration or cryptography for a higher-level maintained interface.
2. **Migrate cryptographic usages.** Update every reported import and operation, making keys, modes, padding, nonces, tags, and encoding explicit.
3. **Replace the dependency.** Remove pycrypto, add the selected maintained package, and regenerate the environment lock data.
4. **Verify cryptographic test vectors.** Confirm known plaintext/ciphertext vectors and backward compatibility with persisted encrypted data.

**Verification**

- `python -m pytest`: Run cryptographic vectors and repository tests.
- `python -m pip check`: Check installed dependency compatibility.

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

This page is generated from [`registry/python.json`](https://github.com/velella-sh/offing/blob/main/registry/python.json), rule `python.package.pycrypto.obsolete`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/python.package.pycrypto.obsolete.html",
      "url": "https://velella.sh/offing/rules/python.package.pycrypto.obsolete.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/python.package.pycrypto.obsolete.html",
      "headline": "PyCrypto is obsolete and vulnerable — dates, impact, migration",
      "description": "The archived project warns that PyCrypto 2.x is unmaintained, obsolete, and contains security vulnerabilities.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "python",
        "critical"
      ],
      "about": {
        "@type": "Thing",
        "name": "PyCrypto is obsolete and vulnerable",
        "identifier": "pkg:pypi/pycrypto"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Archived PyCrypto repository warning",
          "url": "https://github.com/pycrypto/pycrypto"
        },
        {
          "@type": "CreativeWork",
          "name": "PyCrypto project site",
          "url": "https://www.pycrypto.org/"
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
      "@id": "https://velella.sh/offing/rules/python.package.pycrypto.obsolete.html#faq",
      "url": "https://velella.sh/offing/rules/python.package.pycrypto.obsolete.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:pypi/pycrypto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2022-01-27. Affected versions: vers:pypi/*. Source: Archived PyCrypto repository warning (https://github.com/pycrypto/pycrypto)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:pypi/pycrypto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "pycryptodome or cryptography"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:pypi/pycrypto?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:pypi/pycrypto."
          }
        }
      ]
    }
  ]
}
</script>
