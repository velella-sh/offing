---
title: "Oracle GraalVM in Java SE products 24 end of support — dates, impact, migration"
description: "Oracle identifies this JDK line as the final GraalVM included in Java SE products. Entitled customers can still obtain previous updates through My Oracle Support."
layout: doc
permalink: "/rules/java.jvm.graalvm.24.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.graalvm.24.html"
image: "/assets/og/java.jvm.graalvm.24.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.graalvm.24.json"
---

# Oracle GraalVM in Java SE products 24 end of support

**End of support.** The source gives no day. Replacement: Oracle JDK. Source: [Oracle GraalVM in Java SE products support policy](https://www.oracle.com/java/technologies/java-se-support-roadmap.html).

Check a version:

```bash
offing check pkg:generic/oracle-graalvm/java-se
```

Oracle identifies this JDK line as the final GraalVM included in Java SE products. Entitled customers can still obtain previous updates through My Oracle Support.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:generic/oracle-graalvm/java-se` |
| Affected versions | `vers:semver/>=24.0.0\|<25.0.0-0` |
| Date from the source | The source gives no day |
| Replacement | Oracle JDK |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.graalvm.24` |

## Sources

- [Oracle GraalVM in Java SE products support policy](https://www.oracle.com/java/technologies/java-se-support-roadmap.html) (accessed 2026-12-20)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.graalvm.24`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.graalvm.24.html",
      "url": "https://velella.sh/offing/rules/java.jvm.graalvm.24.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.graalvm.24.html",
      "headline": "Oracle GraalVM in Java SE products 24 end of support — dates, impact, migration",
      "description": "Oracle identifies this JDK line as the final GraalVM included in Java SE products. Entitled customers can still obtain previous updates through My Oracle Support.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Oracle GraalVM in Java SE products 24 end of support",
        "identifier": "pkg:generic/oracle-graalvm/java-se"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Oracle GraalVM in Java SE products support policy",
          "url": "https://www.oracle.com/java/technologies/java-se-support-roadmap.html"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.graalvm.24.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.graalvm.24.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/oracle-graalvm/java-se?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support. The source gives no day. Affected versions: vers:semver/>=24.0.0|\u003c25.0.0-0. Source: Oracle GraalVM in Java SE products support policy (https://www.oracle.com/java/technologies/java-se-support-roadmap.html)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/oracle-graalvm/java-se?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Oracle JDK"
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/oracle-graalvm/java-se?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/oracle-graalvm/java-se."
          }
        }
      ]
    }
  ]
}
</script>
