---
title: "The hash and mgf1Hash options of RSA-PSS key generation have been removed — dates, impact, migration"
description: "Node.js removed the hash and mgf1Hash options of RSA-PSS key generation (DEP0154: documentation-only since v16.10.0, runtime deprecation since v20.0.0, end-of-life since v25.0.0)."
layout: doc
permalink: "/rules/nodejs.symbol.crypto.rsa-pss-options.html"
canonical_url: "https://velella.sh/offing/rules/nodejs.symbol.crypto.rsa-pss-options.html"
image: "/assets/og/nodejs.symbol.crypto.rsa-pss-options.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/nodejs.symbol.crypto.rsa-pss-options.json"
---

# The hash and mgf1Hash options of RSA-PSS key generation have been removed

**Removed** as of 2025-10-15. Replacement: the hashAlgorithm and mgf1HashAlgorithm options. Source: [Node.js deprecations: DEP0154](https://nodejs.org/api/deprecations.html).

Check a version:

```bash
offing check pkg:github/nodejs/node
```

Node.js removed the hash and mgf1Hash options of RSA-PSS key generation (DEP0154: documentation-only since v16.10.0, runtime deprecation since v20.0.0, end-of-life since v25.0.0).

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `nodejs` |
| Component | `pkg:github/nodejs/node` |
| Affected versions | `vers:semver/>=25.0.0` |
| Date from the source | 2025-10-15 |
| Replacement | the hashAlgorithm and mgf1HashAlgorithm options |
| Evidence last seen | 2026-10-21 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `nodejs.symbol.crypto.rsa-pss-options` |

## Sources

- [Node.js deprecations: DEP0154](https://nodejs.org/api/deprecations.html) (accessed 2026-12-06)
- [Node.js release index](https://nodejs.org/download/release/index.json) (accessed 2026-12-05)

## Migration

**Constraints**

- Keep the behavior of the code unchanged; check the replacement's argument and return-value differences.

**Steps**

1. **Replace the usage.** Replace each reported use of the hash and mgf1Hash options of RSA-PSS key generation with the hashAlgorithm and mgf1HashAlgorithm options.

**Verification**

- `npm run test --if-present`: Run the repository tests when defined.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Assert.CallTracker has been removed](nodejs.symbol.assert.calltracker.html)
- [Async_hooks.currentId has been removed](nodejs.symbol.async-hooks.currentid.html)
- [Async_hooks.triggerId has been removed](nodejs.symbol.async-hooks.triggerid.html)
- [The Buffer() constructor is deprecated](nodejs.symbol.buffer.constructor.html)
- [The customFds option of child_process has been removed](nodejs.symbol.child-process.customfds.html)
- [New crypto.Certificate() is deprecated](nodejs.symbol.crypto.certificate.html)
- [crypto.createCipher and createDecipher have been removed](nodejs.symbol.crypto.createcipher.html)
- [Crypto.createCredentials has been removed](nodejs.symbol.crypto.createcredentials.html)
- [Crypto.Credentials has been removed](nodejs.symbol.crypto.credentials.html)
- [Crypto.DEFAULT_ENCODING has been removed](nodejs.symbol.crypto.default-encoding.html)
- [Crypto.fips is deprecated](nodejs.symbol.crypto.fips.html)
- [The crypto.Hash constructor is deprecated](nodejs.symbol.crypto.hash.html)

### Same ecosystem

- [Node.js 18 is end-of-life](nodejs.runtime.eol-18.html)
- [Node.js 19 is end-of-life](nodejs.runtime.eol-19.html)
- [Node.js 20 is end-of-life](nodejs.runtime.eol-20.html)
- [Node.js 21 is end-of-life](nodejs.runtime.eol-21.html)
- [Node.js 22 reaches end-of-life on 2027-04-30](nodejs.runtime.eol-22.html)
- [Node.js 23 is end-of-life](nodejs.runtime.eol-23.html)
- [Node.js 24 reaches end-of-life on 2028-04-30](nodejs.runtime.eol-24.html)
- [Node.js 25 is end-of-life](nodejs.runtime.eol-25.html)


## Data

This page is generated from [`registry/nodejs.json`](https://github.com/velella-sh/offing/blob/main/registry/nodejs.json), rule `nodejs.symbol.crypto.rsa-pss-options`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/nodejs.symbol.crypto.rsa-pss-options.html",
      "url": "https://velella.sh/offing/rules/nodejs.symbol.crypto.rsa-pss-options.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/nodejs.symbol.crypto.rsa-pss-options.html",
      "headline": "The hash and mgf1Hash options of RSA-PSS key generation have been removed — dates, impact, migration",
      "description": "Node.js removed the hash and mgf1Hash options of RSA-PSS key generation (DEP0154: documentation-only since v16.10.0, runtime deprecation since v20.0.0, end-of-life since v25.0.0).",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "removed",
        "nodejs",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "The hash and mgf1Hash options of RSA-PSS key generation have been removed",
        "identifier": "pkg:github/nodejs/node"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Node.js deprecations: DEP0154",
          "url": "https://nodejs.org/api/deprecations.html"
        },
        {
          "@type": "CreativeWork",
          "name": "Node.js release index",
          "url": "https://nodejs.org/download/release/index.json"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/nodejs.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/nodejs.symbol.crypto.rsa-pss-options.html#faq",
      "url": "https://velella.sh/offing/rules/nodejs.symbol.crypto.rsa-pss-options.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2025-10-15. Affected versions: vers:semver/>=25.0.0. Source: Node.js deprecations: DEP0154 (https://nodejs.org/api/deprecations.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "the hashAlgorithm and mgf1HashAlgorithm options"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:github/nodejs/node?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:github/nodejs/node."
          }
        }
      ]
    }
  ]
}
</script>
