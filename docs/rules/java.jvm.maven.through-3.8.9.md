---
title: "Apache Maven through 3.8.9 end of life — dates, impact, migration"
description: "Apache Maven's release history marks this version and earlier versions end of life."
layout: doc
permalink: "/rules/java.jvm.maven.through-3.8.9.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.maven.through-3.8.9.html"
image: "/assets/og/java.jvm.maven.through-3.8.9.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.maven.through-3.8.9.json"
---

# Apache Maven through 3.8.9 end of life

**End of life.** The source gives no day. Source: [Apache Maven support policy](https://maven.apache.org/docs/history.html).

Check a version:

```bash
offing check pkg:maven/org.apache.maven/maven
```

Apache Maven's release history marks this version and earlier versions end of life.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of life |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:maven/org.apache.maven/maven` |
| Affected versions | `vers:maven/<=3.8.9` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.maven.through-3.8.9` |

## Sources

- [Apache Maven support policy](https://maven.apache.org/docs/history.html) (accessed 2026-12-20)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.maven.through-3.8.9`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.maven.through-3.8.9.html",
      "url": "https://velella.sh/offing/rules/java.jvm.maven.through-3.8.9.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.maven.through-3.8.9.html",
      "headline": "Apache Maven through 3.8.9 end of life — dates, impact, migration",
      "description": "Apache Maven's release history marks this version and earlier versions end of life.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-life",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Apache Maven through 3.8.9 end of life",
        "identifier": "pkg:maven/org.apache.maven/maven"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Apache Maven support policy",
          "url": "https://maven.apache.org/docs/history.html"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.maven.through-3.8.9.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.maven.through-3.8.9.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:maven/org.apache.maven/maven?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of life. The source gives no day. Affected versions: vers:maven/\u003c=3.8.9. Source: Apache Maven support policy (https://maven.apache.org/docs/history.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:maven/org.apache.maven/maven?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:maven/org.apache.maven/maven."
          }
        }
      ]
    }
  ]
}
</script>
