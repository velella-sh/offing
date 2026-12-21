---
title: "BellSoft Liberica JDK 26 end of commercial support — dates, impact, migration"
description: "BellSoft Liberica JDK support policy gives Sep 2026 for end of commercial support on release line 26."
layout: doc
permalink: "/rules/java.jvm.liberica.26.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.liberica.26.html"
image: "/assets/og/java.jvm.liberica.26.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.liberica.26.json"
---

# BellSoft Liberica JDK 26 end of commercial support

**End of support** as of 2026-09-30. Source: [BellSoft Liberica JDK support policy](https://bell-sw.com/support/).

Check a version:

```bash
offing check pkg:generic/bellsoft-liberica
```

BellSoft Liberica JDK support policy gives Sep 2026 for end of commercial support on release line 26.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:generic/bellsoft-liberica` |
| Affected versions | `vers:semver/>=26.0.0\|<27.0.0-0` |
| Date from the source | 2026-09-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.liberica.26` |

## Sources

- [BellSoft Liberica JDK support policy](https://bell-sw.com/support/) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [BellSoft Liberica JDK 11 end of commercial support](java.jvm.liberica.11.html)
- [BellSoft Liberica JDK 17 end of commercial support](java.jvm.liberica.17.html)
- [BellSoft Liberica JDK 21 end of commercial support](java.jvm.liberica.21.html)
- [BellSoft Liberica JDK 25 end of commercial support](java.jvm.liberica.25.html)
- [BellSoft Liberica JDK 27 end of commercial support](java.jvm.liberica.27.html)
- [BellSoft Liberica JDK 6 end of commercial support](java.jvm.liberica.6.html)
- [BellSoft Liberica JDK 7 end of commercial support](java.jvm.liberica.7.html)
- [BellSoft Liberica JDK 8 end of commercial support](java.jvm.liberica.8.html)

### Same ecosystem

- [Bundled Nashorn scripting is removed](java.api.nashorn.removed.html)
- [AWS SDK for Java 1.x (aws-java-sdk-bom) end of support](java.aws-java-sdk-bom.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-core) end of support](java.aws-java-sdk-core.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-dynamodb) end of support](java.aws-java-sdk-dynamodb.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-ec2) end of support](java.aws-java-sdk-ec2.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk-s3) end of support](java.aws-java-sdk-s3.end-of-support-1.html)
- [AWS SDK for Java 1.x (aws-java-sdk) end of support](java.aws-java-sdk.end-of-support-1.html)
- [Azure Service Bus for Java (com.microsoft.azure) end of support](java.azure-servicebus.end-of-support.html)


## Data

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.liberica.26`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.liberica.26.html",
      "url": "https://velella.sh/offing/rules/java.jvm.liberica.26.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.liberica.26.html",
      "headline": "BellSoft Liberica JDK 26 end of commercial support — dates, impact, migration",
      "description": "BellSoft Liberica JDK support policy gives Sep 2026 for end of commercial support on release line 26.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "BellSoft Liberica JDK 26 end of commercial support",
        "identifier": "pkg:generic/bellsoft-liberica"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "BellSoft Liberica JDK support policy",
          "url": "https://bell-sw.com/support/"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.liberica.26.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.liberica.26.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/bellsoft-liberica?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2026-09-30. Affected versions: vers:semver/>=26.0.0|\u003c27.0.0-0. Source: BellSoft Liberica JDK support policy (https://bell-sw.com/support/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/bellsoft-liberica?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/bellsoft-liberica."
          }
        }
      ]
    }
  ]
}
</script>
