---
title: "util-linux packages for Red Hat Enterprise Linux 10 end of support on 2035-05-31 — dates, impact, migration"
description: "Red Hat Enterprise Linux life cycle gives 2035-05-31 as the end of support date for Red Hat Enterprise Linux 10. This rule covers 4 util-linux package versions recorded for that release."
layout: doc
permalink: "/rules/distro.redhat.util-linux.eos-2035-05-31.html"
canonical_url: "https://velella.sh/offing/rules/distro.redhat.util-linux.eos-2035-05-31.html"
image: "/assets/og/distro.redhat.util-linux.eos-2035-05-31.svg"
review_date: "2026-12-14"
last_modified_at: "2026-12-14"
json_twin: "/rules/distro.redhat.util-linux.eos-2035-05-31.json"
---

# util-linux packages for Red Hat Enterprise Linux 10 end of support on 2035-05-31

**Scheduled end of life** as of 2035-05-31. Source: [Red Hat Enterprise Linux life cycle](https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux).

Check a version:

```bash
offing check pkg:rpm/redhat/util-linux
```

Red Hat Enterprise Linux life cycle gives 2035-05-31 as the end of support date for Red Hat Enterprise Linux 10. This rule covers 4 util-linux package versions recorded for that release.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `distro` |
| Component | `pkg:rpm/redhat/util-linux` |
| Affected versions | `vers:rpm/2.40.2-11.el10_0.12\|2.40.2-15.el10_1\|2.40.2-18.el10_2.20\|2.40.2-24.el10_3.24` |
| Date from the source | 2035-05-31 |
| Evidence last seen | 2026-12-14 |
| Reviewed | 2026-12-14 by ebb-gates@17, drafted by the `distro-packages` importer |
| Review due | 2027-12-14 (365 days after the last review) |
| Rule ID | `distro.redhat.util-linux.eos-2035-05-31` |

## Sources

- [Red Hat Enterprise Linux life cycle](https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux) (accessed 2026-12-14)
- [Red Hat Enterprise Linux util-linux package records](https://access.redhat.com/hydra/rest/securitydata/cve.json?package=util-linux&per_page=1000&page=1) (accessed 2026-12-14)

## Detected by

No built-in detector reads `distro` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/distro.json).

## Related

### Other versions of this product

- [util-linux packages for Red Hat Enterprise Linux 8 end of support on 2029-05-31](distro.redhat.util-linux.eos-2029-05-31.html)
- [util-linux packages for Red Hat Enterprise Linux 9 end of support on 2032-05-31](distro.redhat.util-linux.eos-2032-05-31.html)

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

This page is generated from [`registry/distro.json`](https://github.com/velella-sh/offing/blob/main/registry/distro.json), rule `distro.redhat.util-linux.eos-2035-05-31`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/distro.redhat.util-linux.eos-2035-05-31.html",
      "url": "https://velella.sh/offing/rules/distro.redhat.util-linux.eos-2035-05-31.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/distro.redhat.util-linux.eos-2035-05-31.html",
      "headline": "util-linux packages for Red Hat Enterprise Linux 10 end of support on 2035-05-31 — dates, impact, migration",
      "description": "Red Hat Enterprise Linux life cycle gives 2035-05-31 as the end of support date for Red Hat Enterprise Linux 10. This rule covers 4 util-linux package versions recorded for that release.",
      "inLanguage": "en",
      "dateModified": "2026-12-14",
      "keywords": [
        "scheduled-end-of-life",
        "distro",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "util-linux packages for Red Hat Enterprise Linux 10 end of support on 2035-05-31",
        "identifier": "pkg:rpm/redhat/util-linux"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Red Hat Enterprise Linux life cycle",
          "url": "https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux"
        },
        {
          "@type": "CreativeWork",
          "name": "Red Hat Enterprise Linux util-linux package records",
          "url": "https://access.redhat.com/hydra/rest/securitydata/cve.json?package=util-linux&per_page=1000&page=1"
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
      "@id": "https://velella.sh/offing/rules/distro.redhat.util-linux.eos-2035-05-31.html#faq",
      "url": "https://velella.sh/offing/rules/distro.redhat.util-linux.eos-2035-05-31.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:rpm/redhat/util-linux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2035-05-31. Affected versions: vers:rpm/2.40.2-11.el10_0.12|2.40.2-15.el10_1|2.40.2-18.el10_2.20|2.40.2-24.el10_3.24. Source: Red Hat Enterprise Linux life cycle (https://access.redhat.com/product-life-cycles/api/v1/products?name=Red%20Hat%20Enterprise%20Linux)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:rpm/redhat/util-linux?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:rpm/redhat/util-linux."
          }
        }
      ]
    }
  ]
}
</script>
