---
title: "DefaultHostNetworkHostPortsInPodTemplates feature gate was removed — dates, impact, migration"
description: "Kubernetes 1.31 no longer recognizes the DefaultHostNetworkHostPortsInPodTemplates feature gate. Passing it to a component's feature-gates option fails startup."
layout: doc
permalink: "/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html"
image: "/assets/og/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.json"
---

# DefaultHostNetworkHostPortsInPodTemplates feature gate was removed

**Removed** as of 2024-08-13. Source: [Removed Kubernetes feature gates](https://kubernetes.io/docs/reference/command-line-tools-reference/feature-gates-removed/).

Check a version:

```bash
offing check pkg:generic/kubernetes/feature-gate/DefaultHostNetworkHostPortsInPodTemplates
```

Kubernetes 1.31 no longer recognizes the DefaultHostNetworkHostPortsInPodTemplates feature gate. Passing it to a component's feature-gates option fails startup.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Removed |
| Severity | high |
| Ecosystem | `kubernetes` |
| Component | `pkg:generic/kubernetes/feature-gate/DefaultHostNetworkHostPortsInPodTemplates` |
| Affected versions | `vers:semver/>=1.31.0` |
| Date from the source | 2024-08-13 |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `kubernetes-gates` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed` |

## Sources

- [Removed Kubernetes feature gates](https://kubernetes.io/docs/reference/command-line-tools-reference/feature-gates-removed/) (accessed 2026-12-05)
- [DefaultHostNetworkHostPortsInPodTemplates pinned website front matter](https://github.com/kubernetes/website/blob/b31b96ff7baaf847b827e27b617647d30478bcec/content/en/docs/reference/command-line-tools-reference/feature-gates/DefaultHostNetworkHostPortsInPodTemplates.md) (accessed 2026-12-05)
- [Kubernetes 1.31 release announcement](https://kubernetes.io/blog/2024/08/13/kubernetes-v1-31-release/) (accessed 2026-12-05)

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

This page is generated from [`registry/kubernetes.json`](https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json), rule `kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html",
      "url": "https://velella.sh/offing/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html",
      "headline": "DefaultHostNetworkHostPortsInPodTemplates feature gate was removed — dates, impact, migration",
      "description": "Kubernetes 1.31 no longer recognizes the DefaultHostNetworkHostPortsInPodTemplates feature gate. Passing it to a component's feature-gates option fails startup.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "removed",
        "kubernetes",
        "high"
      ],
      "about": {
        "@type": "Thing",
        "name": "DefaultHostNetworkHostPortsInPodTemplates feature gate was removed",
        "identifier": "pkg:generic/kubernetes/feature-gate/DefaultHostNetworkHostPortsInPodTemplates"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "Removed Kubernetes feature gates",
          "url": "https://kubernetes.io/docs/reference/command-line-tools-reference/feature-gates-removed/"
        },
        {
          "@type": "CreativeWork",
          "name": "DefaultHostNetworkHostPortsInPodTemplates pinned website front matter",
          "url": "https://github.com/kubernetes/website/blob/b31b96ff7baaf847b827e27b617647d30478bcec/content/en/docs/reference/command-line-tools-reference/feature-gates/DefaultHostNetworkHostPortsInPodTemplates.md"
        },
        {
          "@type": "CreativeWork",
          "name": "Kubernetes 1.31 release announcement",
          "url": "https://kubernetes.io/blog/2024/08/13/kubernetes-v1-31-release/"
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
      "@id": "https://velella.sh/offing/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.feature-gate.defaulthostnetworkhostportsinpodtemplates.removed.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/kubernetes/feature-gate/DefaultHostNetworkHostPortsInPodTemplates?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Removed as of 2024-08-13. Affected versions: vers:semver/>=1.31.0. Source: Removed Kubernetes feature gates (https://kubernetes.io/docs/reference/command-line-tools-reference/feature-gates-removed/)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/kubernetes/feature-gate/DefaultHostNetworkHostPortsInPodTemplates?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/kubernetes/feature-gate/DefaultHostNetworkHostPortsInPodTemplates."
          }
        }
      ]
    }
  ]
}
</script>
