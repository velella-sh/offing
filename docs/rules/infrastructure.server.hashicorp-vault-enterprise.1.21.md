---
title: "HashiCorp Vault Enterprise 1.21 end of Enterprise maintenance — dates, impact, migration"
description: "Vault Enterprise support publishes 2027-04-30 for the end of Enterprise maintenance of HashiCorp Vault Enterprise 1.21."
layout: doc
permalink: "/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html"
image: "/assets/og/infrastructure.server.hashicorp-vault-enterprise.1.21.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.json"
---

# HashiCorp Vault Enterprise 1.21 end of Enterprise maintenance

**Scheduled end of life** as of 2027-04-30. Source: [Vault Enterprise support](https://developer.hashicorp.com/vault/docs/enterprise/support).

Check a version:

```bash
offing check pkg:generic/hashicorp-vault-enterprise
```

Vault Enterprise support publishes 2027-04-30 for the end of Enterprise maintenance of HashiCorp Vault Enterprise 1.21.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/hashicorp-vault-enterprise` |
| Affected versions | `vers:semver/>=1.21.0\|<1.22.0` |
| Date from the source | 2027-04-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-infrastructure` importer |
| Review due | 2027-12-20 (365 days after the last review) |
| Rule ID | `infrastructure.server.hashicorp-vault-enterprise.1.21` |

## Sources

- [Vault Enterprise support](https://developer.hashicorp.com/vault/docs/enterprise/support) (accessed 2026-12-20)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

### Other versions of this product

- [HashiCorp Vault Enterprise 1.16 end of Enterprise maintenance](infrastructure.server.hashicorp-vault-enterprise.1.16.html)
- [HashiCorp Vault Enterprise 1.19 end of Enterprise maintenance](infrastructure.server.hashicorp-vault-enterprise.1.19.html)

### Same ecosystem

- [Chrome Manifest V3 drops chrome.browserAction](browser-extension.chrome.browseraction.html)
- [Chrome 139 removed Manifest V2 support](browser-extension.chrome.manifest-v2.html)
- [Microsoft Edge ended consumer support for Manifest V2](browser-extension.edge-consumer.manifest-v2.html)
- [Microsoft Edge Manifest V3 drops chrome.browserAction](browser-extension.edge.browseraction.html)
- [Firefox extension.getURL is deprecated](browser-extension.firefox.extension-geturl.html)
- [Bazel LTS 4 end of life](infrastructure.bazel.end-of-life-4.html)
- [Bazel LTS 5 end of life](infrastructure.bazel.end-of-life-5.html)
- [Bazel LTS 6 end of life](infrastructure.bazel.end-of-life-6.html)


## Data

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.server.hashicorp-vault-enterprise.1.21`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html",
      "url": "https://velella.sh/offing/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html",
      "headline": "HashiCorp Vault Enterprise 1.21 end of Enterprise maintenance — dates, impact, migration",
      "description": "Vault Enterprise support publishes 2027-04-30 for the end of Enterprise maintenance of HashiCorp Vault Enterprise 1.21.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "infrastructure",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "HashiCorp Vault Enterprise 1.21 end of Enterprise maintenance",
        "identifier": "pkg:generic/hashicorp-vault-enterprise"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Vault Enterprise support",
          "url": "https://developer.hashicorp.com/vault/docs/enterprise/support"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.server.hashicorp-vault-enterprise.1.21.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/hashicorp-vault-enterprise?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-04-30. Affected versions: vers:semver/>=1.21.0|\u003c1.22.0. Source: Vault Enterprise support (https://developer.hashicorp.com/vault/docs/enterprise/support)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/hashicorp-vault-enterprise?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/hashicorp-vault-enterprise."
          }
        }
      ]
    }
  ]
}
</script>
