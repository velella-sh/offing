---
title: "org.slf4j:slf4j-log4j12 has moved to org.slf4j:slf4j-reload4j — dates, impact, migration"
description: "The POM of org.slf4j:slf4j-log4j12 2.1.0-alpha1 declares a relocation to org.slf4j:slf4j-reload4j."
layout: doc
permalink: "/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html"
image: "/assets/og/java.maven.org.slf4j.slf4j-log4j12.relocated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.json"
---

# org.slf4j\:slf4j-log4j12 has moved to org.slf4j\:slf4j-reload4j

**Deprecated** as of 2024-01-02. Replacement: org.slf4j\:slf4j-reload4j. Source: [org.slf4j\:slf4j-log4j12 2.1.0-alpha1 POM on Maven Central](https://repo1.maven.org/maven2/org/slf4j/slf4j-log4j12/2.1.0-alpha1/slf4j-log4j12-2.1.0-alpha1.pom).

Check a version:

```bash
offing check pkg:maven/org.slf4j/slf4j-log4j12
```

The POM of org.slf4j\:slf4j-log4j12 2.1.0-alpha1 declares a relocation to org.slf4j\:slf4j-reload4j.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `java` |
| Component | `pkg:maven/org.slf4j/slf4j-log4j12` |
| Affected versions | `vers:maven/>=2.0.13` |
| Date from the source | 2024-01-02 |
| Replacement | org.slf4j\:slf4j-reload4j |
| Evidence last seen | 2026-10-17 |
| Reviewed | 2026-12-06 by codex-agent, drafted by the `java-2` importer |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.maven.org.slf4j.slf4j-log4j12.relocated` |

## Sources

- [org.slf4j\:slf4j-log4j12 2.1.0-alpha1 POM on Maven Central](https://repo1.maven.org/maven2/org/slf4j/slf4j-log4j12/2.1.0-alpha1/slf4j-log4j12-2.1.0-alpha1.pom) (accessed 2026-12-06)

## Migration

**Constraints**

- Replace org.slf4j\:slf4j-log4j12 with org.slf4j\:slf4j-reload4j; the relocation in the artifact's POM names the new coordinates, so keep the version unless you intend to upgrade it.
- Update every module and dependency-management block that names the old coordinates, and remove exclusions that mention them.

**Steps**

1. **Change the dependency coordinates.** Replace the reported `org.slf4j:slf4j-log4j12` dependency with `org.slf4j:slf4j-reload4j`.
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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.org.slf4j.slf4j-log4j12.relocated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html",
      "url": "https://velella.sh/offing/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html",
      "headline": "org.slf4j:slf4j-log4j12 has moved to org.slf4j:slf4j-reload4j — dates, impact, migration",
      "description": "The POM of org.slf4j:slf4j-log4j12 2.1.0-alpha1 declares a relocation to org.slf4j:slf4j-reload4j.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "java",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "org.slf4j:slf4j-log4j12 has moved to org.slf4j:slf4j-reload4j",
        "identifier": "pkg:maven/org.slf4j/slf4j-log4j12"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "org.slf4j:slf4j-log4j12 2.1.0-alpha1 POM on Maven Central",
          "url": "https://repo1.maven.org/maven2/org/slf4j/slf4j-log4j12/2.1.0-alpha1/slf4j-log4j12-2.1.0-alpha1.pom"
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
      "@id": "https://velella.sh/offing/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.org.slf4j.slf4j-log4j12.relocated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.slf4j/slf4j-log4j12?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2024-01-02. Affected versions: vers:maven/>=2.0.13. Source: org.slf4j:slf4j-log4j12 2.1.0-alpha1 POM on Maven Central (https://repo1.maven.org/maven2/org/slf4j/slf4j-log4j12/2.1.0-alpha1/slf4j-log4j12-2.1.0-alpha1.pom)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/org.slf4j/slf4j-log4j12?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "org.slf4j:slf4j-reload4j"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.slf4j/slf4j-log4j12?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.slf4j/slf4j-log4j12."
          }
        }
      ]
    }
  ]
}
</script>
