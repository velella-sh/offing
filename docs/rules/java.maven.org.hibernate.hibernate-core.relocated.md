---
title: "org.hibernate:hibernate-core has moved to org.hibernate.orm:hibernate-core — dates, impact, migration"
description: "The POM of org.hibernate:hibernate-core 8.0.0.Beta1 declares a relocation to org.hibernate.orm:hibernate-core."
layout: doc
permalink: "/rules/java.maven.org.hibernate.hibernate-core.relocated.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-core.relocated.html"
image: "/assets/og/java.maven.org.hibernate.hibernate-core.relocated.svg"
review_date: "2026-12-09"
last_modified_at: "2026-12-09"
json_twin: "/rules/java.maven.org.hibernate.hibernate-core.relocated.json"
---

# org.hibernate\:hibernate-core has moved to org.hibernate.orm\:hibernate-core

**Deprecated.** The source gives no day. Replacement: org.hibernate.orm\:hibernate-core. Source: [org.hibernate\:hibernate-core 8.0.0.Beta1 POM on Maven Central](https://repo1.maven.org/maven2/org/hibernate/hibernate-core/8.0.0.Beta1/hibernate-core-8.0.0.Beta1.pom).

Check a version:

```bash
offing check pkg:maven/org.hibernate/hibernate-core
```

The POM of org.hibernate\:hibernate-core 8.0.0.Beta1 declares a relocation to org.hibernate.orm\:hibernate-core.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `java` |
| Component | `pkg:maven/org.hibernate/hibernate-core` |
| Affected versions | `vers:maven/>=7.4.11.Final\|<=8.0.0.Beta1` |
| Date from the source | The source gives no day |
| Replacement | org.hibernate.orm\:hibernate-core |
| Evidence last seen | 2026-12-09 |
| Reviewed | 2026-12-09 by ebb-gates@4, drafted by the `java-2` importer |
| Review due | 2027-06-07 (180 days after the last review) |
| Rule ID | `java.maven.org.hibernate.hibernate-core.relocated` |

## Sources

- [org.hibernate\:hibernate-core 8.0.0.Beta1 POM on Maven Central](https://repo1.maven.org/maven2/org/hibernate/hibernate-core/8.0.0.Beta1/hibernate-core-8.0.0.Beta1.pom) (accessed 2026-12-09)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Same ecosystem

- [Bundled Nashorn scripting is removed](java.api.nashorn.removed.html)
- [Maven 3.9.10 is removed from ASF download servers](java.cle.maven.21649.203ac0f414b3d2f4.html)
- [Maven 3.9.13 is removed from ASF download servers](java.cle.maven.21657.c027f04509365276.html)
- [Maven 3.9.14 is removed from ASF download servers](java.cle.maven.21658.527ce2f28b9b3421.html)
- [Maven 1.1.0 is removed from ASF download servers](java.cle.maven.28274.c37dd51d0c9df238.html)
- [Maven 2.0.11 is removed from ASF download servers](java.cle.maven.28275.116546830bff9aa4.html)
- [Maven 2.2.1 is removed from ASF download servers](java.cle.maven.28276.eb72d387aeec7806.html)
- [Maven 3.0.4 is removed from ASF download servers](java.cle.maven.28277.4a37fccb72df2bc1.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.org.hibernate.hibernate-core.relocated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-core.relocated.html",
      "url": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-core.relocated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-core.relocated.html",
      "headline": "org.hibernate:hibernate-core has moved to org.hibernate.orm:hibernate-core — dates, impact, migration",
      "description": "The POM of org.hibernate:hibernate-core 8.0.0.Beta1 declares a relocation to org.hibernate.orm:hibernate-core.",
      "inLanguage": "en",
      "dateModified": "2026-12-09",
      "keywords": [
        "deprecated",
        "java",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "org.hibernate:hibernate-core has moved to org.hibernate.orm:hibernate-core",
        "identifier": "pkg:maven/org.hibernate/hibernate-core"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "org.hibernate:hibernate-core 8.0.0.Beta1 POM on Maven Central",
          "url": "https://repo1.maven.org/maven2/org/hibernate/hibernate-core/8.0.0.Beta1/hibernate-core-8.0.0.Beta1.pom"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/java.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-core.relocated.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-core.relocated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.hibernate/hibernate-core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:maven/>=7.4.11.Final|\u003c=8.0.0.Beta1. Source: org.hibernate:hibernate-core 8.0.0.Beta1 POM on Maven Central (https://repo1.maven.org/maven2/org/hibernate/hibernate-core/8.0.0.Beta1/hibernate-core-8.0.0.Beta1.pom)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/org.hibernate/hibernate-core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "org.hibernate.orm:hibernate-core"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.hibernate/hibernate-core?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.hibernate/hibernate-core."
          }
        }
      ]
    }
  ]
}
</script>
