---
title: "Azure Kubernetes Service 1.30 reaches the end of standard support — dates, impact, migration"
description: "Azure Kubernetes Service lists 2025-08-22 as the standard support boundary for 1.30."
layout: doc
permalink: "/rules/kubernetes.managed.azure-aks.1.30.0.standard.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.managed.azure-aks.1.30.0.standard.html"
image: "/assets/og/kubernetes.managed.azure-aks.1.30.0.standard.svg"
review_date: "2026-12-06"
last_modified_at: "2026-12-06"
json_twin: "/rules/kubernetes.managed.azure-aks.1.30.0.standard.json"
---

# Azure Kubernetes Service 1.30 reaches the end of standard support

**End of support** as of 2025-08-22. Replacement: Plan an upgrade to Azure Kubernetes Service 1.35.. Source: [Azure Kubernetes Service calendar, 1.30: standard support](https://learn.microsoft.com/en-us/azure/aks/supported-kubernetes-versions).

Check a version:

```bash
offing check pkg:generic/azure-aks
```

Azure Kubernetes Service lists 2025-08-22 as the standard support boundary for 1.30.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | End of support |
| Severity | high |
| Ecosystem | `kubernetes` |
| Component | `pkg:generic/azure-aks` |
| Affected versions | `vers:semver/>=1.30.0\|<1.31.0` |
| Date from the source | 2025-08-22 |
| Replacement | Plan an upgrade to Azure Kubernetes Service 1.35. |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-06 by gemini-agent, drafted by the `managed-azure-kubernetes` importer |
| Review due | 2027-12-06 (365 days after the last review) |
| Rule ID | `kubernetes.managed.azure-aks.1.30.0.standard` |

## Sources

- [Azure Kubernetes Service calendar, 1.30: standard support](https://learn.microsoft.com/en-us/azure/aks/supported-kubernetes-versions) (accessed 2026-12-06)

## Detected by

The [`kubernetes`](../detectors/kubernetes.md) detector. See [Detectors](../DETECTORS.md) and [Compatibility](../COMPATIBILITY.md).

## Related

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

This page is generated from [`registry/kubernetes.json`](https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json), rule `kubernetes.managed.azure-aks.1.30.0.standard`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.managed.azure-aks.1.30.0.standard.html",
      "url": "https://velella.sh/offing/rules/kubernetes.managed.azure-aks.1.30.0.standard.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.managed.azure-aks.1.30.0.standard.html",
      "headline": "Azure Kubernetes Service 1.30 reaches the end of standard support — dates, impact, migration",
      "description": "Azure Kubernetes Service lists 2025-08-22 as the standard support boundary for 1.30.",
      "inLanguage": "en",
      "dateModified": "2026-12-06",
      "keywords": [
        "end-of-support",
        "kubernetes",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "Azure Kubernetes Service 1.30 reaches the end of standard support",
        "identifier": "pkg:generic/azure-aks"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Azure Kubernetes Service calendar, 1.30: standard support",
          "url": "https://learn.microsoft.com/en-us/azure/aks/supported-kubernetes-versions"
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
      "@id": "https://velella.sh/offing/rules/kubernetes.managed.azure-aks.1.30.0.standard.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.managed.azure-aks.1.30.0.standard.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/azure-aks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "End of support as of 2025-08-22. Affected versions: vers:semver/>=1.30.0|\u003c1.31.0. Source: Azure Kubernetes Service calendar, 1.30: standard support (https://learn.microsoft.com/en-us/azure/aks/supported-kubernetes-versions)."
          }
        },
        {
          "@type": "Question",
          "name": "What replaces pkg:generic/azure-aks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Plan an upgrade to Azure Kubernetes Service 1.35."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/azure-aks?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/azure-aks."
          }
        }
      ]
    }
  ]
}
</script>
