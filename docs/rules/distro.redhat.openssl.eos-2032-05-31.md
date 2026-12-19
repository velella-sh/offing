---
title: "openssl packages for Red Hat Enterprise Linux 9 end of support on 2032-05-31 — dates, impact, migration"
description: "Red Hat Enterprise Linux life cycle gives 2032-05-31 as the end of support date for Red Hat Enterprise Linux 9. This rule covers 37 openssl package versions recorded for that release."
layout: doc
permalink: "/rules/distro.redhat.openssl.eos-2032-05-31.html"
canonical_url: "https://velella.sh/offing/rules/distro.redhat.openssl.eos-2032-05-31.html"
image: "/assets/og/distro.redhat.openssl.eos-2032-05-31.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/distro.redhat.openssl.eos-2032-05-31.json"
---

# openssl packages for Red Hat Enterprise Linux 9 end of support on 2032-05-31

**Scheduled end of life** as of 2032-05-31. Source: [Red Hat Enterprise Linux life cycle](https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux).

Check a version:

```bash
offing check pkg:rpm/redhat/openssl
```

Red Hat Enterprise Linux life cycle gives 2032-05-31 as the end of support date for Red Hat Enterprise Linux 9. This rule covers 37 openssl package versions recorded for that release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `distro` |
| Component | `pkg:rpm/redhat/openssl` |
| Affected versions | `vers:rpm/3.0.1-41.el9_0\|3.0.1-43.el9_0\|3.0.1-46.el9_0\|3.0.1-46.el9_0.6\|3.0.1-46.el9_0.7\|3.0.1-47.el9_1\|3.0.7-6.el9_2\|3.0.7-16.el9_2\|3.0.7-18.el9_2\|3.0.7-18.el9_2.2\|3.0.7-18.el9_2.3\|3.0.7-18.el9_2.4\|3.0.7-18.el9_2.5\|3.0.7-25.el9_3\|3.0.7-27.el9\|3.0.7-28.el9_4\|3.0.7-29.el9_4\|3.0.7-29.el9_4.1\|3.0.7-29.el9_4.2\|3.0.7-29.el9_4.3\|3.0.7-29.el9_4.4\|3.2.2-6.el9_5\|3.2.2-6.el9_5.1\|3.2.2-7.el9_6.1\|3.2.2-7.el9_6.2\|3.2.2-7.el9_6.4\|3.5.1-3.el9\|3.5.1-4.el9_7\|3.5.1-7.el9_7\|3.5.5-2.el9_8\|3.5.5-3.el9_8\|3.5.5-4.el9_8\|3.5.8-1.el9_8\|3.5.8-2.el9_8\|3.5.9-1.el9_8.1\|3.5.9-1.el9_9\|3.5.10-1.el9_9` |
| Date from the source | 2032-05-31 |
| Evidence last seen | 2026-12-14 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `distro-packages` importer |
| Review due | 2027-12-14 (365 days after the last review) |
| Rule ID | `distro.redhat.openssl.eos-2032-05-31` |

## Sources

- [Red Hat Enterprise Linux life cycle](https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux) (accessed 2026-12-14)
- [Red Hat Enterprise Linux openssl package records](https://access.redhat.com/hydra/rest/securitydata/cve.json?package=openssl&per_page=1000&page=1) (accessed 2026-12-14)

## Detected by

No built-in detector reads `distro` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/distro.json).

## Related

### Other versions of this product

- [openssl packages for Red Hat Enterprise Linux 8 end of support on 2029-05-31](distro.redhat.openssl.eos-2029-05-31.html)
- [openssl packages for Red Hat Enterprise Linux 10 end of support on 2035-05-31](distro.redhat.openssl.eos-2035-05-31.html)

### Same ecosystem

- [apt packages for Alpine Linux 3.21 community end of life on 2025-05-01](distro.alpine.apt.eol-2025-05-01.html)
- [apt packages for Alpine Linux 3.22 community end of life on 2025-11-01](distro.alpine.apt.eol-2025-11-01.html)
- [apt packages for Alpine Linux 3.23 community end of life on 2026-05-01](distro.alpine.apt.eol-2026-05-01.html)
- [apt packages for Alpine Linux 3.25 community end of life on 2027-05-01](distro.alpine.apt.eol-2027-05-01.html)
- [bash packages for Alpine Linux 3.22 main end of life on 2027-05-01](distro.alpine.bash.eol-2027-05-01.html)
- [bash packages for Alpine Linux 3.23 main end of life on 2027-11-01](distro.alpine.bash.eol-2027-11-01.html)
- [bash packages for Alpine Linux 3.24 main end of life on 2028-06-01](distro.alpine.bash.eol-2028-06-01.html)
- [bash packages for Alpine Linux 3.25 main end of life on 2028-11-01](distro.alpine.bash.eol-2028-11-01.html)


## Data

This page is generated from [`registry/distro.json`](https://github.com/velella-sh/offing/blob/main/registry/distro.json), rule `distro.redhat.openssl.eos-2032-05-31`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/distro.redhat.openssl.eos-2032-05-31.html",
      "url": "https://velella.sh/offing/rules/distro.redhat.openssl.eos-2032-05-31.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/distro.redhat.openssl.eos-2032-05-31.html",
      "headline": "openssl packages for Red Hat Enterprise Linux 9 end of support on 2032-05-31 — dates, impact, migration",
      "description": "Red Hat Enterprise Linux life cycle gives 2032-05-31 as the end of support date for Red Hat Enterprise Linux 9. This rule covers 37 openssl package versions recorded for that release.",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "scheduled-end-of-life",
        "distro",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "openssl packages for Red Hat Enterprise Linux 9 end of support on 2032-05-31",
        "identifier": "pkg:rpm/redhat/openssl"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Red Hat Enterprise Linux life cycle",
          "url": "https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux"
        },
        {
          "@type": "CreativeWork",
          "name": "Red Hat Enterprise Linux openssl package records",
          "url": "https://access.redhat.com/hydra/rest/securitydata/cve.json?package=openssl&per_page=1000&page=1"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/distro.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/distro.redhat.openssl.eos-2032-05-31.html#faq",
      "url": "https://velella.sh/offing/rules/distro.redhat.openssl.eos-2032-05-31.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:rpm/redhat/openssl?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2032-05-31. Affected versions: vers:rpm/3.0.1-41.el9_0|3.0.1-43.el9_0|3.0.1-46.el9_0|3.0.1-46.el9_0.6|3.0.1-46.el9_0.7|3.0.1-47.el9_1|3.0.7-6.el9_2|3.0.7-16.el9_2|3.0.7-18.el9_2|3.0.7-18.el9_2.2|3.0.7-18.el9_2.3|3.0.7-18.el9_2.4|3.0.7-18.el9_2.5|3.0.7-25.el9_3|3.0.7-27.el9|3.0.7-28.el9_4|3.0.7-29.el9_4|3.0.7-29.el9_4.1|3.0.7-29.el9_4.2|3.0.7-29.el9_4.3|3.0.7-29.el9_4.4|3.2.2-6.el9_5|3.2.2-6.el9_5.1|3.2.2-7.el9_6.1|3.2.2-7.el9_6.2|3.2.2-7.el9_6.4|3.5.1-3.el9|3.5.1-4.el9_7|3.5.1-7.el9_7|3.5.5-2.el9_8|3.5.5-3.el9_8|3.5.5-4.el9_8|3.5.8-1.el9_8|3.5.8-2.el9_8|3.5.9-1.el9_8.1|3.5.9-1.el9_9|3.5.10-1.el9_9. Source: Red Hat Enterprise Linux life cycle (https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:rpm/redhat/openssl?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:rpm/redhat/openssl."
          }
        }
      ]
    }
  ]
}
</script>
