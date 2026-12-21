---
title: "@types/socket.io-client is deprecated — dates, impact, migration"
description: "npm marks @types/socket.io-client as deprecated: \"This is a stub types definition. socket.io-client provides its own type definitions, so you do not need this installed.\""
layout: doc
permalink: "/rules/npm.package.types.socket.io-client.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/npm.package.types.socket.io-client.deprecated.html"
image: "/assets/og/npm.package.types.socket.io-client.deprecated.svg"
review_date: "2026-12-19"
last_modified_at: "2026-12-19"
json_twin: "/rules/npm.package.types.socket.io-client.deprecated.json"
---

# @types/socket.io-client is deprecated

**Deprecated.** The source gives no day. Replacement: socket.io-client. Source: [@types/socket.io-client official npm registry metadata](https://registry.npmjs.org/@types%2fsocket.io-client).

Check a version:

```bash
offing check pkg:npm/%40types/socket.io-client
```

npm marks @types/socket.io-client as deprecated: "This is a stub types definition. socket.io-client provides its own type definitions, so you do not need this installed."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | low |
| Ecosystem | `npm` |
| Component | `pkg:npm/%40types/socket.io-client` |
| Affected versions | `vers:npm/3.0.0` |
| Date from the source | The source gives no day |
| Replacement | socket.io-client |
| Evidence last seen | 2026-10-19 |
| Reviewed | 2026-12-19 by ebb-gates@23, drafted by the `npm-deprecated` importer |
| Review due | 2027-12-19 (365 days after the last review) |
| Rule ID | `npm.package.types.socket.io-client.deprecated` |

## Sources

- [@types/socket.io-client official npm registry metadata](https://registry.npmjs.org/@types%2fsocket.io-client) (accessed 2026-12-19)

## Migration

**Constraints**

- @types/socket.io-client only declares types; socket.io-client now ships its own declarations, so no conflicting ambient definition may remain.

**Steps**

1. **Remove the stub types package.** Remove @types/socket.io-client from devDependencies and any explicit reference to it, such as a tsconfig.json compilerOptions.types entry.
2. **Use the bundled declarations.** Keep socket.io-client on a version that ships its own type definitions and import its types from socket.io-client.

**Verification**

- `npm run build --if-present`: Type-check and build with socket.io-client's own declarations.
- `npm run test --if-present`: Run the repository tests when defined.

## Detected by

The `npm` detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [@angular/animations 20 upstream LTS ended](npm.framework.angular.angular.animations.20.support.html)
- [@angular/common 20 upstream LTS ended](npm.framework.angular.angular.common.20.support.html)
- [@angular/compiler-cli 20 upstream LTS ended](npm.framework.angular.angular.compiler-cli.20.support.html)
- [@angular/compiler 20 upstream LTS ended](npm.framework.angular.angular.compiler.20.support.html)
- [@angular/elements 20 upstream LTS ended](npm.framework.angular.angular.elements.20.support.html)
- [@angular/forms 20 upstream LTS ended](npm.framework.angular.angular.forms.20.support.html)
- [@angular/language-service 20 upstream LTS ended](npm.framework.angular.angular.language-service.20.support.html)
- [@angular/localize 20 upstream LTS ended](npm.framework.angular.angular.localize.20.support.html)


## Data

This page is generated from [`registry/npm.json`](https://github.com/velella-sh/offing/blob/main/registry/npm.json), rule `npm.package.types.socket.io-client.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/npm.package.types.socket.io-client.deprecated.html",
      "url": "https://velella.sh/offing/rules/npm.package.types.socket.io-client.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/npm.package.types.socket.io-client.deprecated.html",
      "headline": "@types/socket.io-client is deprecated — dates, impact, migration",
      "description": "npm marks @types/socket.io-client as deprecated: \"This is a stub types definition. socket.io-client provides its own type definitions, so you do not need this installed.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-19",
      "keywords": [
        "deprecated",
        "npm",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "@types/socket.io-client is deprecated",
        "identifier": "pkg:npm/%40types/socket.io-client"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "@types/socket.io-client official npm registry metadata",
          "url": "https://registry.npmjs.org/@types%2fsocket.io-client"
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
      "@id": "https://velella.sh/offing/rules/npm.package.types.socket.io-client.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/npm.package.types.socket.io-client.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:npm/%40types/socket.io-client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:npm/3.0.0. Source: @types/socket.io-client official npm registry metadata (https://registry.npmjs.org/@types%2fsocket.io-client)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:npm/%40types/socket.io-client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "socket.io-client"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:npm/%40types/socket.io-client?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:npm/%40types/socket.io-client."
          }
        }
      ]
    }
  ]
}
</script>
