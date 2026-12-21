---
title: "Red Hat build of OpenJDK 21 end of Extended Life Cycle Support — dates, impact, migration"
description: "Red Hat build of OpenJDK support policy gives September 30, 2031 for end of Extended Life Cycle Support on release line 21."
layout: doc
permalink: "/rules/java.jvm.redhat.21.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.redhat.21.html"
image: "/assets/og/java.jvm.redhat.21.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.redhat.21.json"
---

# Red Hat build of OpenJDK 21 end of Extended Life Cycle Support

**End of extended support** as of 2031-09-30. Source: [Red Hat build of OpenJDK support policy](https://access.redhat.com/kb/1299013).

Check a version:

```bash
offing check pkg:generic/redhat-build-of-openjdk
```

Red Hat build of OpenJDK support policy gives September 30, 2031 for end of Extended Life Cycle Support on release line 21.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | high |
| Ecosystem | `java` |
| Component | `pkg:generic/redhat-build-of-openjdk` |
| Affected versions | `vers:semver/>=21.0.0\|<22.0.0-0` |
| Date from the source | 2031-09-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.redhat.21` |

## Sources

- [Red Hat build of OpenJDK support policy](https://access.redhat.com/kb/1299013) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Red Hat build of OpenJDK 11 end of Extended Life Cycle Support](java.jvm.redhat.11.html)
- [Red Hat build of OpenJDK 17 end of Extended Life Cycle Support](java.jvm.redhat.17.html)
- [Red Hat build of OpenJDK 25 end of Extended Life Cycle Support](java.jvm.redhat.25.html)
- [Red Hat build of OpenJDK 6 end of full support](java.jvm.redhat.6.html)
- [Red Hat build of OpenJDK 7 end of full support](java.jvm.redhat.7.html)
- [Red Hat build of OpenJDK 8 end of Extended Life Cycle Support](java.jvm.redhat.8.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.redhat.21`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.redhat.21.html",
      "url": "https://velella.sh/offing/rules/java.jvm.redhat.21.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.redhat.21.html",
      "headline": "Red Hat build of OpenJDK 21 end of Extended Life Cycle Support — dates, impact, migration",
      "description": "Red Hat build of OpenJDK support policy gives September 30, 2031 for end of Extended Life Cycle Support on release line 21.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "end-of-extended-support",
        "java",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Red Hat build of OpenJDK 21 end of Extended Life Cycle Support",
        "identifier": "pkg:generic/redhat-build-of-openjdk"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Red Hat build of OpenJDK support policy",
          "url": "https://access.redhat.com/kb/1299013"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.redhat.21.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.redhat.21.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/redhat-build-of-openjdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2031-09-30. Affected versions: vers:semver/>=21.0.0|\u003c22.0.0-0. Source: Red Hat build of OpenJDK support policy (https://access.redhat.com/kb/1299013)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/redhat-build-of-openjdk?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/redhat-build-of-openjdk."
          }
        }
      ]
    }
  ]
}
</script>
