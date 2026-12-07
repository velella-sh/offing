---
title: "Is Amazon EKS end of life? — versions, dates, sources"
description: "Some Amazon EKS releases are end of life. EKS 1.30 and earlier clusters are past end of extended support. The source gives no day."
permalink: "/eol/amazon-eks.html"
canonical_url: "https://velella.sh/offing/eol/amazon-eks.html"
---

# Is Amazon EKS end of life?

**Some Amazon EKS releases are end of life.** EKS 1.30 and earlier clusters are past end of extended support. The source gives no day. This page lists 14 reviewed lifecycle rules for `pkg:generic/amazon-eks`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:generic/amazon-eks
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [EKS 1.30 and earlier clusters are past end of extended support](../rules/kubernetes.amazon-eks.1-30-and-older.html) | End of life | The source gives no day | `vers:semver/<1.31.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [EKS 1.33 cluster is past end of standard support](../rules/kubernetes.amazon-eks.1-33.html) | End of support | 2026-07-29 | `vers:semver/>=1.33.0\|<1.34.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [EKS 1.32 cluster is past end of standard support](../rules/kubernetes.amazon-eks.1-32.html) | End of support | 2026-03-23 | `vers:semver/>=1.32.0\|<1.33.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html), [AWS Security Hub CSPM: EKS standard support changes](https://docs.aws.amazon.com/securityhub/latest/userguide/controls-change-log.html) |
| [EKS 1.31 cluster is past end of standard support](../rules/kubernetes.amazon-eks.1-31.html) | End of support | 2025-11-26 | `vers:semver/>=1.31.0\|<1.32.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html), [AWS Security Hub CSPM: EKS standard support changes](https://docs.aws.amazon.com/securityhub/latest/userguide/controls-change-log.html) |
| [Amazon EKS 1.37 reaches the end of extended support](../rules/kubernetes.managed.amazon-eks.1.37.0.extended.html) | End of extended support | 2028-12-01 | `vers:semver/>=1.37.0\|<1.38.0` | [Amazon EKS calendar, 1.37: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [Amazon EKS 1.36 reaches the end of extended support](../rules/kubernetes.managed.amazon-eks.1.36.0.extended.html) | End of extended support | 2028-08-02 | `vers:semver/>=1.36.0\|<1.37.0` | [Amazon EKS calendar, 1.36: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [Amazon EKS 1.35 reaches the end of extended support](../rules/kubernetes.managed.amazon-eks.1.35.0.extended.html) | End of extended support | 2028-03-27 | `vers:semver/>=1.35.0\|<1.36.0` | [Amazon EKS calendar, 1.35: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [Amazon EKS 1.34 reaches the end of extended support](../rules/kubernetes.managed.amazon-eks.1.34.0.extended.html) | End of extended support | 2027-12-02 | `vers:semver/>=1.34.0\|<1.35.0` | [Amazon EKS calendar, 1.34: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [Amazon EKS 1.33 reaches the end of extended support](../rules/kubernetes.managed.amazon-eks.1.33.0.extended.html) | End of extended support | 2027-07-29 | `vers:semver/>=1.33.0\|<1.34.0` | [Amazon EKS calendar, 1.33: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [Amazon EKS 1.32 reaches the end of extended support](../rules/kubernetes.managed.amazon-eks.1.32.0.extended.html) | End of extended support | 2027-03-23 | `vers:semver/>=1.32.0\|<1.33.0` | [Amazon EKS calendar, 1.32: extended support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [Amazon EKS 1.37 reaches the end of standard support](../rules/kubernetes.managed.amazon-eks.1.37.0.standard.html) | Scheduled end of life | 2027-12-01 | `vers:semver/>=1.37.0\|<1.38.0` | [Amazon EKS calendar, 1.37: standard support](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [EKS 1.36 cluster is scheduled to leave standard support](../rules/kubernetes.amazon-eks.1-36.html) | Scheduled end of life | 2027-08-02 | `vers:semver/>=1.36.0\|<1.37.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [EKS 1.35 cluster is scheduled to leave standard support](../rules/kubernetes.amazon-eks.1-35.html) | Scheduled end of life | 2027-03-27 | `vers:semver/>=1.35.0\|<1.36.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |
| [EKS 1.34 cluster is scheduled to leave standard support](../rules/kubernetes.amazon-eks.1-34.html) | Scheduled end of life | 2026-12-02 | `vers:semver/>=1.34.0\|<1.35.0` | [Amazon EKS: Understand the Kubernetes version lifecycle](https://docs.aws.amazon.com/eks/latest/userguide/kubernetes-versions.html) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/amazon-eks.html#faq",
  "url": "https://velella.sh/offing/eol/amazon-eks.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Amazon EKS end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Amazon EKS releases are end of life. EKS 1.30 and earlier clusters are past end of extended support. The source gives no day. This page lists 14 reviewed lifecycle rules for pkg:generic/amazon-eks, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Amazon EKS?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:generic/amazon-eks."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Amazon EKS dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
