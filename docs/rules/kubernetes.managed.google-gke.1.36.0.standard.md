---
title: "Google Kubernetes Engine 1.36 reaches the end of standard support — dates, impact, migration"
description: "Google Kubernetes Engine lists 2027-08-09 as the standard support boundary for 1.36."
layout: doc
permalink: "/rules/kubernetes.managed.google-gke.1.36.0.standard.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.managed.google-gke.1.36.0.standard.html"
image: "/assets/og/kubernetes.managed.google-gke.1.36.0.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/kubernetes.managed.google-gke.1.36.0.standard.json"
---

# Google Kubernetes Engine 1.36 reaches the end of standard support

**Scheduled end of life** as of 2027-08-09. Replacement: Plan an upgrade to Google Kubernetes Engine 1.37.. Source: [Google Kubernetes Engine calendar, 1.36: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule).

Check a version:

```bash
offing check pkg:generic/google-gke
```

Google Kubernetes Engine lists 2027-08-09 as the standard support boundary for 1.36.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Scheduled end of life |
| Severity | low |
| Ecosystem | `kubernetes` |
| Component | `pkg:generic/google-gke` |
| Affected versions | `vers:semver/>=1.36.0\|<1.37.0` |
| Date from the source | 2027-08-09 |
| Replacement | Plan an upgrade to Google Kubernetes Engine 1.37. |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-google-kubernetes` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `kubernetes.managed.google-gke.1.36.0.standard` |

## Sources

- [Google Kubernetes Engine calendar, 1.36: standard support](https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule) (accessed 2026-12-06)

## Detected by

The [`kubernetes`](../detectors/kubernetes.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

### Other versions of this product

- [Google Kubernetes Engine 1.31 reaches the end of extended support](kubernetes.managed.google-gke.1.31.0.extended.html)
- [Google Kubernetes Engine 1.31 reaches the end of standard support](kubernetes.managed.google-gke.1.31.0.standard.html)
- [Google Kubernetes Engine 1.32 reaches the end of extended support](kubernetes.managed.google-gke.1.32.0.extended.html)
- [Google Kubernetes Engine 1.33 reaches the end of extended support](kubernetes.managed.google-gke.1.33.0.extended.html)
- [Google Kubernetes Engine 1.34 reaches the end of extended support](kubernetes.managed.google-gke.1.34.0.extended.html)
- [Google Kubernetes Engine 1.34 reaches the end of standard support](kubernetes.managed.google-gke.1.34.0.standard.html)
- [Google Kubernetes Engine 1.35 reaches the end of extended support](kubernetes.managed.google-gke.1.35.0.extended.html)
- [Google Kubernetes Engine 1.35 reaches the end of standard support](kubernetes.managed.google-gke.1.35.0.standard.html)
- [Google Kubernetes Engine 1.36 reaches the end of extended support](kubernetes.managed.google-gke.1.36.0.extended.html)
- [Google Kubernetes Engine 1.37 reaches the end of extended support](kubernetes.managed.google-gke.1.37.0.extended.html)
- [Google Kubernetes Engine 1.37 reaches the end of standard support](kubernetes.managed.google-gke.1.37.0.standard.html)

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

This page is generated from [`registry/kubernetes.json`](https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json), rule `kubernetes.managed.google-gke.1.36.0.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.managed.google-gke.1.36.0.standard.html",
      "url": "https://velella.sh/offing/rules/kubernetes.managed.google-gke.1.36.0.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.managed.google-gke.1.36.0.standard.html",
      "headline": "Google Kubernetes Engine 1.36 reaches the end of standard support — dates, impact, migration",
      "description": "Google Kubernetes Engine lists 2027-08-09 as the standard support boundary for 1.36.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "scheduled-end-of-life",
        "kubernetes",
        "low"
      ],
      "about": {
        "@type": "Thing",
        "name": "Google Kubernetes Engine 1.36 reaches the end of standard support",
        "identifier": "pkg:generic/google-gke"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Google Kubernetes Engine calendar, 1.36: standard support",
          "url": "https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule"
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
      "@id": "https://velella.sh/offing/rules/kubernetes.managed.google-gke.1.36.0.standard.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.managed.google-gke.1.36.0.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/google-gke?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Scheduled end of life as of 2027-08-09. Affected versions: vers:semver/>=1.36.0|\u003c1.37.0. Source: Google Kubernetes Engine calendar, 1.36: standard support (https://docs.cloud.google.com/kubernetes-engine/docs/release-schedule)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/google-gke?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Plan an upgrade to Google Kubernetes Engine 1.37."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/google-gke?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/google-gke."
          }
        }
      ]
    }
  ]
}
</script>
