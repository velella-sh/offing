---
title: "crypto-js is deprecated — dates, impact, migration"
description: "npm marks crypto-js as deprecated: \"Active development of CryptoJS has been discontinued. This library is no longer maintained.\""
layout: doc
permalink: "/rules/npm.package.crypto-js.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.crypto-js.deprecated.html"
image: "/assets/og/npm.package.crypto-js.deprecated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/npm.package.crypto-js.deprecated.json"
---

# crypto-js is deprecated

**Deprecated.** The source gives no day. Replacement: Web Crypto API (globalThis.crypto.subtle) or a maintained cryptography library. Source: [crypto-js registry deprecation notice](https://www.npmjs.com/package/crypto-js).

Check a version:

```bash
offing check pkg:npm/crypto-js
```

npm marks crypto-js as deprecated: "Active development of CryptoJS has been discontinued. This library is no longer maintained."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | high |
| Ecosystem | `npm` |
| Component | `pkg:npm/crypto-js` |
| Affected versions | `vers:npm/*` |
| Date from the source | The source gives no day |
| Replacement | Web Crypto API (globalThis.crypto.subtle) or a maintained cryptography library |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `npm.package.crypto-js.deprecated` |

## Sources

- [crypto-js registry deprecation notice](https://www.npmjs.com/package/crypto-js) (accessed 2026-12-06)
- [crypto-js registry metadata](https://registry.npmjs.org/crypto-js/latest) (accessed 2026-12-06)
- [crypto-js registry document and README](https://registry.npmjs.org/crypto-js) (accessed 2026-12-06)

## Migration

**Constraints**

- Preserve the algorithms, modes, padding, key derivation, and output encodings each call site relies on, so data encrypted before the change still decrypts afterwards.

**Steps**

1. **Audit every cryptographic call.** List each hash, cipher, KDF, HMAC, and encoding call with its algorithm, mode, padding, IV, and key size.
2. **Reimplement with a maintained implementation.** Replace each call with the Web Crypto API or a maintained library that supports the same algorithms and parameters.
3. **Remove crypto-js.** Remove crypto-js from dependencies and the lockfile once no call sites remain.

**Verification**

- `npm run test --if-present`: Round-trip existing ciphertext and compare known-answer vectors in the repository tests.
- `npm run build --if-present`: Type-check and build every affected entry point.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [abab is deprecated](npm.package.abab.deprecated.html)
- [@alwaysmeticulous/cli majors 1 are deprecated](npm.package.alwaysmeticulous.cli.major-1.deprecated.html)
- [@alwaysmeticulous/common majors 1 are deprecated](npm.package.alwaysmeticulous.common.major-1.deprecated.html)
- [@angular/core v18 and older are no longer supported](npm.package.angular.core.v18-and-older.end-of-support.html)
- [@angular/core v19 is no longer supported](npm.package.angular.core.v19.end-of-support.html)
- [Angular 20 long-term support ended on 2026-11-28](npm.package.angular.core.v20.scheduled-end-of-life.html)
- [@angular/core v21 reaches end of life on 2027-06-30](npm.package.angular.core.v21.scheduled-end-of-life.html)
- [@angular/core v22 reaches end of life on 2028-06-30](npm.package.angular.core.v22.scheduled-end-of-life.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.crypto-js.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.crypto-js.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.crypto-js.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.crypto-js.deprecated.html",
      "headline": "crypto-js is deprecated — dates, impact, migration",
      "description": "npm marks crypto-js as deprecated: \"Active development of CryptoJS has been discontinued. This library is no longer maintained.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "npm",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "crypto-js is deprecated",
        "identifier": "pkg:npm/crypto-js"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "crypto-js registry deprecation notice",
          "url": "https://www.npmjs.com/package/crypto-js"
        },
        {
          "@type": "CreativeWork",
          "name": "crypto-js registry metadata",
          "url": "https://registry.npmjs.org/crypto-js/latest"
        },
        {
          "@type": "CreativeWork",
          "name": "crypto-js registry document and README",
          "url": "https://registry.npmjs.org/crypto-js"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/npm.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/npm.package.crypto-js.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.crypto-js.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/crypto-js?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/*. Source: crypto-js registry deprecation notice (https://www.npmjs.com/package/crypto-js)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/crypto-js?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Web Crypto API (globalThis.crypto.subtle) or a maintained cryptography library"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/crypto-js?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/crypto-js."
          }
        }
      ]
    }
  ]
}
</script>
