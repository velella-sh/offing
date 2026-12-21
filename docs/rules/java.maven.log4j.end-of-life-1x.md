---
title: "Apache Log4j 1.x reached end of life — dates, impact, migration"
description: "The Apache Logging Services Project Management Committee announced on 2015-08-05 that Log4j 1.x had reached end of life. Maven Central lists the releases under log4j:log4j."
layout: doc
permalink: "/rules/java.maven.log4j.end-of-life-1x.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.log4j.end-of-life-1x.html"
image: "/assets/og/java.maven.log4j.end-of-life-1x.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.maven.log4j.end-of-life-1x.json"
---

# Apache Log4j 1.x reached end of life

**End of life** as of 2015-08-05. Source: [Download Apache Log4j 1.2 and end-of-life notice](https://logging.apache.org/log4j/1.x/download.html).

Check a version:

```bash
offing check pkg:maven/log4j/log4j
```

The Apache Logging Services Project Management Committee announced on 2015-08-05 that Log4j 1.x had reached end of life. Maven Central lists the releases under log4j\:log4j.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/log4j/log4j` |
| Affected versions | `vers:maven/>=1.0.0\|<2.0.0` |
| Date from the source | 2015-08-05 |
| Evidence last seen | 2026-12-02 |
| Reviewed | 2026-12-06 by claude-agent |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.maven.log4j.end-of-life-1x` |

## Sources

- [Download Apache Log4j 1.2 and end-of-life notice](https://logging.apache.org/log4j/1.x/download.html) (accessed 2026-12-06)
- [log4j\:log4j version metadata on Maven Central](https://repo.maven.apache.org/maven2/log4j/log4j/maven-metadata.xml) (accessed 2026-12-02)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.log4j.end-of-life-1x`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.log4j.end-of-life-1x.html",
      "url": "https://velella.sh/offing/rules/java.maven.log4j.end-of-life-1x.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.log4j.end-of-life-1x.html",
      "headline": "Apache Log4j 1.x reached end of life — dates, impact, migration",
      "description": "The Apache Logging Services Project Management Committee announced on 2015-08-05 that Log4j 1.x had reached end of life. Maven Central lists the releases under log4j:log4j.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-life",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Apache Log4j 1.x reached end of life",
        "identifier": "pkg:maven/log4j/log4j"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Download Apache Log4j 1.2 and end-of-life notice",
          "url": "https://logging.apache.org/log4j/1.x/download.html"
        },
        {
          "@type": "CreativeWork",
          "name": "log4j:log4j version metadata on Maven Central",
          "url": "https://repo.maven.apache.org/maven2/log4j/log4j/maven-metadata.xml"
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
      "@id": "https://velella.sh/offing/rules/java.maven.log4j.end-of-life-1x.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.log4j.end-of-life-1x.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/log4j/log4j?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life as of 2015-08-05. Affected versions: vers:maven/>=1.0.0|\u003c2.0.0. Source: Download Apache Log4j 1.2 and end-of-life notice (https://logging.apache.org/log4j/1.x/download.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/log4j/log4j?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/log4j/log4j."
          }
        }
      ]
    }
  ]
}
</script>
