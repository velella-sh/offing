---
title: "IBM Semeru Runtimes 17 end of availability — dates, impact, migration"
description: "IBM Semeru Runtimes support policy gives 31 Jan 2029 for end of availability on release line 17."
layout: doc
permalink: "/rules/java.jvm.semeru.17.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.semeru.17.html"
image: "/assets/og/java.jvm.semeru.17.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.semeru.17.json"
---

# IBM Semeru Runtimes 17 end of availability

**Scheduled end of life** as of 2029-01-31. Source: [IBM Semeru Runtimes support policy](https://www.ibm.com/support/pages/semeru-runtimes-support/).

Check a version:

```bash
offing check pkg:generic/ibm-semeru-runtime
```

IBM Semeru Runtimes support policy gives 31 Jan 2029 for end of availability on release line 17.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:generic/ibm-semeru-runtime` |
| Affected versions | `vers:semver/>=17.0.0\|<18.0.0-0` |
| Date from the source | 2029-01-31 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.semeru.17` |

## Sources

- [IBM Semeru Runtimes support policy](https://www.ibm.com/support/pages/semeru-runtimes-support/) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [IBM Semeru Runtimes 11 end of availability](java.jvm.semeru.11.html)
- [IBM Semeru Runtimes 21 end of availability](java.jvm.semeru.21.html)
- [IBM Semeru Runtimes 25 end of availability](java.jvm.semeru.25.html)
- [IBM Semeru Runtimes 27 end of availability](java.jvm.semeru.27.html)
- [IBM Semeru Runtimes 8 end of availability](java.jvm.semeru.8.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.semeru.17`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.semeru.17.html",
      "url": "https://velella.sh/offing/rules/java.jvm.semeru.17.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.semeru.17.html",
      "headline": "IBM Semeru Runtimes 17 end of availability — dates, impact, migration",
      "description": "IBM Semeru Runtimes support policy gives 31 Jan 2029 for end of availability on release line 17.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "IBM Semeru Runtimes 17 end of availability",
        "identifier": "pkg:generic/ibm-semeru-runtime"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "IBM Semeru Runtimes support policy",
          "url": "https://www.ibm.com/support/pages/semeru-runtimes-support/"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.semeru.17.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.semeru.17.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/ibm-semeru-runtime?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2029-01-31. Affected versions: vers:semver/>=17.0.0|\u003c18.0.0-0. Source: IBM Semeru Runtimes support policy (https://www.ibm.com/support/pages/semeru-runtimes-support/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/ibm-semeru-runtime?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/ibm-semeru-runtime."
          }
        }
      ]
    }
  ]
}
</script>
