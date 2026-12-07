---
title: "org.hibernate:hibernate-entitymanager has moved to org.hibernate.orm:hibernate-entitymanager — dates, impact, migration"
description: "The POM of org.hibernate:hibernate-entitymanager 6.0.0.Alpha7 declares a relocation to org.hibernate.orm:hibernate-entitymanager."
layout: doc
permalink: "/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html"
canonical_url: "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html"
image: "/assets/og/java.maven.org.hibernate.hibernate-entitymanager.relocated.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.json"
---

# org.hibernate\:hibernate-entitymanager has moved to org.hibernate.orm\:hibernate-entitymanager

**Deprecated** as of 2019-11-24. Replacement: org.hibernate.orm\:hibernate-entitymanager. Source: [org.hibernate\:hibernate-entitymanager 6.0.0.Alpha7 POM on Maven Central](https://repo1.maven.org/maven2/org/hibernate/hibernate-entitymanager/6.0.0.Alpha7/hibernate-entitymanager-6.0.0.Alpha7.pom).

Check a version:

```bash
offing check pkg:maven/org.hibernate/hibernate-entitymanager
```

The POM of org.hibernate\:hibernate-entitymanager 6.0.0.Alpha7 declares a relocation to org.hibernate.orm\:hibernate-entitymanager.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `java` |
| Component | `pkg:maven/org.hibernate/hibernate-entitymanager` |
| Affected versions | `vers:maven/>=6.0.0.Alpha3` |
| Date from the source | 2019-11-24 |
| Replacement | org.hibernate.orm\:hibernate-entitymanager |
| Evidence last seen | 2026-10-20 |
| Reviewed | 2026-12-06 by claude-agent, drafted by the `java-2` importer |
| Review due | 2027-06-04 (180 days after the last review) |
| Rule ID | `java.maven.org.hibernate.hibernate-entitymanager.relocated` |

## Sources

- [org.hibernate\:hibernate-entitymanager 6.0.0.Alpha7 POM on Maven Central](https://repo1.maven.org/maven2/org/hibernate/hibernate-entitymanager/6.0.0.Alpha7/hibernate-entitymanager-6.0.0.Alpha7.pom) (accessed 2026-12-06)
- [Hibernate ORM 6.0 releases (6.0.0.Alpha3 release date)](https://hibernate.org/orm/releases/6.0/) (accessed 2026-12-06)

## Migration

**Constraints**

- Replace org.hibernate\:hibernate-entitymanager with org.hibernate.orm\:hibernate-entitymanager; the relocation in the artifact's POM names the new coordinates, so keep the version unless you intend to upgrade it.
- Update every module and dependency-management block that names the old coordinates, and remove exclusions that mention them.

**Steps**

1. **Change the dependency coordinates.** Replace the reported `org.hibernate:hibernate-entitymanager` dependency with `org.hibernate.orm:hibernate-entitymanager`.
2. **Align other declarations.** Update every other pom.xml, Gradle build file, version catalog, and BOM override that names the old coordinates.

**Verification**

- `./mvnw -B dependency:tree || ./gradlew dependencies`: Confirm the old coordinates are gone from the resolved dependency graph.
- `./mvnw -B verify || ./gradlew build`: Build and test the project with the new coordinates.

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.maven.org.hibernate.hibernate-entitymanager.relocated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html",
      "url": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html",
      "headline": "org.hibernate:hibernate-entitymanager has moved to org.hibernate.orm:hibernate-entitymanager — dates, impact, migration",
      "description": "The POM of org.hibernate:hibernate-entitymanager 6.0.0.Alpha7 declares a relocation to org.hibernate.orm:hibernate-entitymanager.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "deprecated",
        "java",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "org.hibernate:hibernate-entitymanager has moved to org.hibernate.orm:hibernate-entitymanager",
        "identifier": "pkg:maven/org.hibernate/hibernate-entitymanager"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "org.hibernate:hibernate-entitymanager 6.0.0.Alpha7 POM on Maven Central",
          "url": "https://repo1.maven.org/maven2/org/hibernate/hibernate-entitymanager/6.0.0.Alpha7/hibernate-entitymanager-6.0.0.Alpha7.pom"
        },
        {
          "@type": "CreativeWork",
          "name": "Hibernate ORM 6.0 releases (6.0.0.Alpha3 release date)",
          "url": "https://hibernate.org/orm/releases/6.0/"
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
      "@id": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html#faq",
      "url": "https://velella.sh/offing/rules/java.maven.org.hibernate.hibernate-entitymanager.relocated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.hibernate/hibernate-entitymanager?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated as of 2019-11-24. Affected versions: vers:maven/>=6.0.0.Alpha3. Source: org.hibernate:hibernate-entitymanager 6.0.0.Alpha7 POM on Maven Central (https://repo1.maven.org/maven2/org/hibernate/hibernate-entitymanager/6.0.0.Alpha7/hibernate-entitymanager-6.0.0.Alpha7.pom)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:maven/org.hibernate/hibernate-entitymanager?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "org.hibernate.orm:hibernate-entitymanager"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.hibernate/hibernate-entitymanager?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.hibernate/hibernate-entitymanager."
          }
        }
      ]
    }
  ]
}
</script>
