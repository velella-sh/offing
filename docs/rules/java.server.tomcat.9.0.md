---
title: "Apache Tomcat 9.0 end of support — dates, impact, migration"
description: "Apache Tomcat 9.0.x support announcement publishes 2027-03-31 for the end of support of Apache Tomcat 9.0."
layout: doc
permalink: "/rules/java.server.tomcat.9.0.html"
canonical_url: "https://velella.sh/offing/rules/java.server.tomcat.9.0.html"
image: "/assets/og/java.server.tomcat.9.0.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.server.tomcat.9.0.json"
---

# Apache Tomcat 9.0 end of support

**Scheduled end of life** as of 2027-03-31. Source: [Apache Tomcat 9.0.x support announcement](https://tomcat.apache.org/tomcat-9.0.x-eos.html).

Check a version:

```bash
offing check pkg:maven/org.apache.tomcat/tomcat
```

Apache Tomcat 9.0.x support announcement publishes 2027-03-31 for the end of support of Apache Tomcat 9.0.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:maven/org.apache.tomcat/tomcat` |
| Affected versions | `vers:maven/>=9.0.0\|<9.1.0` |
| Date from the source | 2027-03-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@32, drafted by the `server-software-java` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.server.tomcat.9.0` |

## Sources

- [Apache Tomcat 9.0.x support announcement](https://tomcat.apache.org/tomcat-9.0.x-eos.html) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Apache Tomcat 10.0 end of life](java.server.tomcat.10.0.html)
- [Apache Tomcat 8.5 end of life](java.server.tomcat.8.5.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.server.tomcat.9.0`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.server.tomcat.9.0.html",
      "url": "https://velella.sh/offing/rules/java.server.tomcat.9.0.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.server.tomcat.9.0.html",
      "headline": "Apache Tomcat 9.0 end of support — dates, impact, migration",
      "description": "Apache Tomcat 9.0.x support announcement publishes 2027-03-31 for the end of support of Apache Tomcat 9.0.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Apache Tomcat 9.0 end of support",
        "identifier": "pkg:maven/org.apache.tomcat/tomcat"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache Tomcat 9.0.x support announcement",
          "url": "https://tomcat.apache.org/tomcat-9.0.x-eos.html"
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
      "@id": "https://velella.sh/offing/rules/java.server.tomcat.9.0.html#faq",
      "url": "https://velella.sh/offing/rules/java.server.tomcat.9.0.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.apache.tomcat/tomcat?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-03-31. Affected versions: vers:maven/>=9.0.0|\u003c9.1.0. Source: Apache Tomcat 9.0.x support announcement (https://tomcat.apache.org/tomcat-9.0.x-eos.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.apache.tomcat/tomcat?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.apache.tomcat/tomcat."
          }
        }
      ]
    }
  ]
}
</script>
