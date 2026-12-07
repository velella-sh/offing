---
title: "grafana-community/tempo-distributed Helm chart has deprecated versions — dates, impact, migration"
description: "The publisher marks the listed older chart versions deprecated."
layout: doc
permalink: "/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html"
image: "/assets/og/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.json"
---

# grafana-community/tempo-distributed Helm chart has deprecated versions

**Deprecated.** The source gives no day. Source: [grafana-community Helm chart index](https://grafana-community.github.io/helm-charts/index.yaml).

Check a version:

```bash
offing check pkg:generic/helm-chart/grafana-community/tempo-distributed
```

The publisher marks the listed older chart versions deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `kubernetes` |
| Component | `pkg:generic/helm-chart/grafana-community/tempo-distributed` |
| Affected versions | `vers:semver/1.61.3` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `helm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated` |

## Sources

- [grafana-community Helm chart index](https://grafana-community.github.io/helm-charts/index.yaml) (accessed 2026-12-05)
- [grafana-community/tempo-distributed on Artifact Hub](https://artifacthub.io/packages/helm/grafana-community/tempo-distributed) (accessed 2026-12-05)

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

This page is generated from [`registry/kubernetes.json`](https://github.com/velella-sh/offing/blob/main/registry/kubernetes.json), rule `kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html",
      "headline": "grafana-community/tempo-distributed Helm chart has deprecated versions — dates, impact, migration",
      "description": "The publisher marks the listed older chart versions deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "kubernetes",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "grafana-community/tempo-distributed Helm chart has deprecated versions",
        "identifier": "pkg:generic/helm-chart/grafana-community/tempo-distributed"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "grafana-community Helm chart index",
          "url": "https://grafana-community.github.io/helm-charts/index.yaml"
        },
        {
          "@type": "CreativeWork",
          "name": "grafana-community/tempo-distributed on Artifact Hub",
          "url": "https://artifacthub.io/packages/helm/grafana-community/tempo-distributed"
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
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.grafana-community.tempo-distributed.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/helm-chart/grafana-community/tempo-distributed?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/1.61.3. Source: grafana-community Helm chart index (https://grafana-community.github.io/helm-charts/index.yaml)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/helm-chart/grafana-community/tempo-distributed?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/helm-chart/grafana-community/tempo-distributed."
          }
        }
      ]
    }
  ]
}
</script>
