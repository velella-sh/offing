---
title: "Amazon EKS 1.37 reaches the end of extended support — dates, impact, migration"
description: "Amazon EKS lists 2028-12-01 as the extended support boundary for 1.37."
layout: doc
permalink: "/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html"
image: "/assets/og/kubernetes.managed.amazon-eks.1.37.0.extended.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/kubernetes.managed.amazon-eks.1.37.0.extended.json"
---

# Amazon EKS 1.37 reaches the end of extended support

**End of extended support** as of 2028-12-01. Source: [Amazon EKS calendar, 1.37: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html).

Check a version:

```bash
offing check pkg:generic/amazon-eks
```

Amazon EKS lists 2028-12-01 as the extended support boundary for 1.37.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of extended support |
| Severity | low |
| Ecosystem | `kubernetes` |
| Component | `pkg:generic/amazon-eks` |
| Affected versions | `vers:semver/>=1.37.0\|<1.38.0` |
| Date from the source | 2028-12-01 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-aws-kubernetes` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `kubernetes.managed.amazon-eks.1.37.0.extended` |

## Sources

- [Amazon EKS calendar, 1.37: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) (accessed 2026-12-06)

## Detected by

The [`kubernetes`](../detectors/kubernetes.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Amazon EKS 1.32 reaches the end of extended support](kubernetes.managed.amazon-eks.1.32.0.extended.html)
- [Amazon EKS 1.33 reaches the end of extended support](kubernetes.managed.amazon-eks.1.33.0.extended.html)
- [Amazon EKS 1.34 reaches the end of extended support](kubernetes.managed.amazon-eks.1.34.0.extended.html)
- [Amazon EKS 1.35 reaches the end of extended support](kubernetes.managed.amazon-eks.1.35.0.extended.html)
- [Amazon EKS 1.36 reaches the end of extended support](kubernetes.managed.amazon-eks.1.36.0.extended.html)
- [Amazon EKS 1.37 reaches the end of standard support](kubernetes.managed.amazon-eks.1.37.0.standard.html)

### Same ecosystem

- [MutatingWebhookConfiguration admissionregistration.k8s.io/v1beta1 is no longer served](kubernetes.admissionregistration-k8s-io.mutatingwebhookconfiguration.v1beta1.removed.html)
- [ValidatingWebhookConfiguration admissionregistration.k8s.io/v1beta1 is no longer served](kubernetes.admissionregistration-k8s-io.validatingwebhookconfiguration.v1beta1.removed.html)
- [EKS 1.30 and earlier clusters are past end of extended support](kubernetes.amazon-eks.1-30-and-older.html)
- [EKS 1.31 cluster is past end of standard support](kubernetes.amazon-eks.1-31.html)
- [EKS 1.32 cluster is past end of standard support](kubernetes.amazon-eks.1-32.html)
- [EKS 1.33 cluster is past end of standard support](kubernetes.amazon-eks.1-33.html)
- [EKS 1.34 cluster is scheduled to leave standard support](kubernetes.amazon-eks.1-34.html)
- [EKS 1.35 cluster is scheduled to leave standard support](kubernetes.amazon-eks.1-35.html)


## Data

This page is generated from [`registry/kubernetes.json`](https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json), rule `kubernetes.managed.amazon-eks.1.37.0.extended`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html",
      "url": "https://velella.sh/offing/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html",
      "headline": "Amazon EKS 1.37 reaches the end of extended support — dates, impact, migration",
      "description": "Amazon EKS lists 2028-12-01 as the extended support boundary for 1.37.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-extended-support",
        "kubernetes",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Amazon EKS 1.37 reaches the end of extended support",
        "identifier": "pkg:generic/amazon-eks"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Amazon EKS calendar, 1.37: extended support",
          "url": "https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.managed.amazon-eks.1.37.0.extended.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/amazon-eks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of extended support as of 2028-12-01. Affected versions: vers:semver/>=1.37.0|\u003c1.38.0. Source: Amazon EKS calendar, 1.37: extended support (https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/amazon-eks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/amazon-eks."
          }
        }
      ]
    }
  ]
}
</script>
