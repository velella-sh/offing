---
title: "mysql:mysql-connector-java has moved to com.mysql:mysql-connector-j — dates, impact, migration"
description: "The POM of mysql:mysql-connector-java 8.0.33 declares a relocation to com.mysql:mysql-connector-j. Its message says: \"MySQL Connector/J artifacts moved to reverse-DNS compliant Maven 2+ coordinates.\""
layout: doc
permalink: "/rules/java.maven.mysql.mysql-connector-java.relocated.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.mysql.mysql-connector-java.relocated.html"
image: "/assets/og/java.maven.mysql.mysql-connector-java.relocated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/java.maven.mysql.mysql-connector-java.relocated.json"
---

# mysql\:mysql-connector-java has moved to com.mysql\:mysql-connector-j

**Deprecated** as of 2022-10-11. Replacement: com.mysql\:mysql-connector-j. Source: [mysql\:mysql-connector-java 8.0.33 POM on Maven Central](https://repo1.maven.org/maven2/mysql/mysql-connector-java/8.0.33/mysql-connector-java-8.0.33.pom).

Check a version:

```bash
offing check pkg:maven/mysql/mysql-connector-java
```

The POM of mysql\:mysql-connector-java 8.0.33 declares a relocation to com.mysql\:mysql-connector-j. Its message says: "MySQL Connector/J artifacts moved to reverse-DNS compliant Maven 2+ coordinates."

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `java` |
| Component | `pkg:maven/mysql/mysql-connector-java` |
| Affected versions | `vers:maven/>=8.0.31` |
| Date from the source | 2022-10-11 |
| Replacement | com.mysql\:mysql-connector-j |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `java-2` importer |
| Review due | 2027-06-03 (180 days after the last review) |
| Rule ID | `java.maven.mysql.mysql-connector-java.relocated` |

## Sources

- [mysql\:mysql-connector-java 8.0.33 POM on Maven Central](https://repo1.maven.org/maven2/mysql/mysql-connector-java/8.0.33/mysql-connector-java-8.0.33.pom) (accessed 2026-12-04)
- [Connector/J 8.0.31 relocation](https://dev.mysql.com/doc/relnotes/connector-j/en/news-8-0-31.html) (accessed 2026-12-05)

## Migration

**Constraints**

- Replace mysql\:mysql-connector-java with com.mysql\:mysql-connector-j; the relocation in the artifact's POM names the new coordinates, so keep the version unless you intend to upgrade it.
- Update every module and dependency-management block that names the old coordinates, and remove exclusions that mention them.

**Steps**

1. **Change the dependency coordinates.** Replace the reported `mysql:mysql-connector-java` dependency with `com.mysql:mysql-connector-j`.
2. **Align other declarations.** Update every other pom.xml, Gradle build file, version catalog, and BOM override that names the old coordinates.

**Verification**

- `./mvnw -B dependency:tree || ./gradlew dependencies`: Confirm the old coordinates are gone from the resolved dependency graph.
- `./mvnw -B verify || ./gradlew build`: Build and test the project with the new coordinates.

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.mysql.mysql-connector-java.relocated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.mysql.mysql-connector-java.relocated.html",
      "url": "https://velella.sh/offing/rules/java.maven.mysql.mysql-connector-java.relocated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.mysql.mysql-connector-java.relocated.html",
      "headline": "mysql:mysql-connector-java has moved to com.mysql:mysql-connector-j — dates, impact, migration",
      "description": "The POM of mysql:mysql-connector-java 8.0.33 declares a relocation to com.mysql:mysql-connector-j. Its message says: \"MySQL Connector/J artifacts moved to reverse-DNS compliant Maven 2+ coordinates.\"",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "java",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "mysql:mysql-connector-java has moved to com.mysql:mysql-connector-j",
        "identifier": "pkg:maven/mysql/mysql-connector-java"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "mysql:mysql-connector-java 8.0.33 POM on Maven Central",
          "url": "https://repo1.maven.org/maven2/mysql/mysql-connector-java/8.0.33/mysql-connector-java-8.0.33.pom"
        },
        {
          "@type": "CreativeWork",
          "name": "Connector/J 8.0.31 relocation",
          "url": "https://dev.mysql.com/doc/relnotes/connector-j/en/news-8-0-31.html"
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
      "@id": "https://velella.sh/offing/rules/java.maven.mysql.mysql-connector-java.relocated.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.mysql.mysql-connector-java.relocated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/mysql/mysql-connector-java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2022-10-11. Affected versions: vers:maven/>=8.0.31. Source: mysql:mysql-connector-java 8.0.33 POM on Maven Central (https://repo1.maven.org/maven2/mysql/mysql-connector-java/8.0.33/mysql-connector-java-8.0.33.pom)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/mysql/mysql-connector-java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "com.mysql:mysql-connector-j"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/mysql/mysql-connector-java?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/mysql/mysql-connector-java."
          }
        }
      ]
    }
  ]
}
</script>
