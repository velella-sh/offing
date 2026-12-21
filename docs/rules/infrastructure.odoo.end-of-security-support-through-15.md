---
title: "Odoo Community 15.0 and older are outside upstream security support — dates, impact, migration"
description: "The public Odoo source repository lists 15.0 and older as unsupported under its security policy. The policy gives no support-end dates."
layout: doc
permalink: "/rules/infrastructure.odoo.end-of-security-support-through-15.html"
canonical_url: "https://velella.sh/offing/rules/infrastructure.odoo.end-of-security-support-through-15.html"
image: "/assets/og/infrastructure.odoo.end-of-security-support-through-15.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/infrastructure.odoo.end-of-security-support-through-15.json"
---

# Odoo Community 15.0 and older are outside upstream security support

**End of support.** The source gives no day. Source: [Odoo source repository security policy](https://github.com/odoo/odoo/security/policy).

Check a version:

```bash
offing check pkg:generic/odoo
```

The public Odoo source repository lists 15.0 and older as unsupported under its security policy. The policy gives no support-end dates.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `infrastructure` |
| Component | `pkg:generic/odoo` |
| Affected versions | `vers:semver/<16.0.0-0` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-11-28 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `infrastructure.odoo.end-of-security-support-through-15` |

## Sources

- [Odoo source repository security policy](https://github.com/odoo/odoo/security/policy) (accessed 2026-12-06)
- [Odoo standard vs. extended support](https://www.odoo.com/documentation/18.0/administration/standard_extended_support.html) (accessed 2026-12-06)

## Detected by

No built-in detector reads `infrastructure` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json).

## Related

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

This page is generated from [`registry/infrastructure.json`](https://github.com/velella-sh/offing/blob/main/registry/infrastructure.json), rule `infrastructure.odoo.end-of-security-support-through-15`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/infrastructure.odoo.end-of-security-support-through-15.html",
      "url": "https://velella.sh/offing/rules/infrastructure.odoo.end-of-security-support-through-15.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/infrastructure.odoo.end-of-security-support-through-15.html",
      "headline": "Odoo Community 15.0 and older are outside upstream security support — dates, impact, migration",
      "description": "The public Odoo source repository lists 15.0 and older as unsupported under its security policy. The policy gives no support-end dates.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "infrastructure",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Odoo Community 15.0 and older are outside upstream security support",
        "identifier": "pkg:generic/odoo"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Odoo source repository security policy",
          "url": "https://github.com/odoo/odoo/security/policy"
        },
        {
          "@type": "CreativeWork",
          "name": "Odoo standard vs. extended support",
          "url": "https://www.odoo.com/documentation/18.0/administration/standard_extended_support.html"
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
      "@id": "https://velella.sh/offing/rules/infrastructure.odoo.end-of-security-support-through-15.html#faq",
      "url": "https://velella.sh/offing/rules/infrastructure.odoo.end-of-security-support-through-15.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/odoo?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:semver/\u003c16.0.0-0. Source: Odoo source repository security policy (https://github.com/odoo/odoo/security/policy)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/odoo?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/odoo."
          }
        }
      ]
    }
  ]
}
</script>
