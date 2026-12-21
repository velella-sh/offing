---
title: "Azul Zulu (Azul Core) 25 end of commercial support — dates, impact, migration"
description: "Azul Zulu (Azul Core) support policy gives Sept 2033 for end of commercial support on release line 25."
layout: doc
permalink: "/rules/java.jvm.zulu.25.html"
canonical_url: "https://velella.sh/offing/rules/java.jvm.zulu.25.html"
image: "/assets/og/java.jvm.zulu.25.svg"
review_date: "2026-12-20"
last_modified_at: "2026-12-20"
json_twin: "/rules/java.jvm.zulu.25.json"
---

# Azul Zulu (Azul Core) 25 end of commercial support

**Scheduled end of life** as of 2033-09-30. Source: [Azul Zulu (Azul Core) support policy](https://www.azul.com/products/azul-support-roadmap/).

Check a version:

```bash
offing check pkg:generic/azul-zulu
```

Azul Zulu (Azul Core) support policy gives Sept 2033 for end of commercial support on release line 25.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `java` |
| Component | `pkg:generic/azul-zulu` |
| Affected versions | `vers:semver/>=25.0.0\|<26.0.0-0` |
| Date from the source | 2033-09-30 |
| Evidence last seen | 2026-12-20 |
| Reviewed | 2026-12-20 by ebb-gates@26, drafted by the `jvm-vendors` importer |
| Review due | 2027-06-18 (180 days after the last review) |
| Rule ID | `java.jvm.zulu.25` |

## Sources

- [Azul Zulu (Azul Core) support policy](https://www.azul.com/products/azul-support-roadmap/) (accessed 2026-12-20)

## Detected by

The [`java`](../detectors/java.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Azul Zulu (Azul Core) 11 end of commercial support](java.jvm.zulu.11.html)
- [Azul Zulu (Azul Core) 17 end of commercial support](java.jvm.zulu.17.html)
- [Azul Zulu (Azul Core) 21 end of commercial support](java.jvm.zulu.21.html)
- [Azul Zulu (Azul Core) 27 end of commercial support](java.jvm.zulu.27.html)
- [Azul Zulu (Azul Core) 8 end of commercial support](java.jvm.zulu.8.html)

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

This page is generated from [`registry/java.json`](https://github.com/velella-sh/offing/blob/main/registry/java.json), rule `java.jvm.zulu.25`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/java.jvm.zulu.25.html",
      "url": "https://velella.sh/offing/rules/java.jvm.zulu.25.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/java.jvm.zulu.25.html",
      "headline": "Azul Zulu (Azul Core) 25 end of commercial support — dates, impact, migration",
      "description": "Azul Zulu (Azul Core) support policy gives Sept 2033 for end of commercial support on release line 25.",
      "inLanguage": "en",
      "dateModified": "2026-12-20",
      "keywords": [
        "scheduled-end-of-life",
        "java",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azul Zulu (Azul Core) 25 end of commercial support",
        "identifier": "pkg:generic/azul-zulu"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Azul Zulu (Azul Core) support policy",
          "url": "https://www.azul.com/products/azul-support-roadmap/"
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
      "@id": "https://velella.sh/offing/rules/java.jvm.zulu.25.html#faq",
      "url": "https://velella.sh/offing/rules/java.jvm.zulu.25.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/azul-zulu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2033-09-30. Affected versions: vers:semver/>=25.0.0|\u003c26.0.0-0. Source: Azul Zulu (Azul Core) support policy (https://www.azul.com/products/azul-support-roadmap/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/azul-zulu?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/azul-zulu."
          }
        }
      ]
    }
  ]
}
</script>
