---
title: "argo/argocd-applicationset Helm chart is deprecated — dates, impact, migration"
description: "The publisher marks the newest chart version (1.12.1) deprecated."
layout: doc
permalink: "/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html"
image: "/assets/og/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.json"
---

# argo/argocd-applicationset Helm chart is deprecated

**Deprecated.** The source gives no day. Source: [argo Helm chart index](https://argoproj.github.io/argo-helm/index.yaml).

Check a version:

```bash
offing check pkg:generic/helm-chart/argo/argocd-applicationset
```

The publisher marks the newest chart version (1.12.1) deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `helm-charts` |
| Component | `pkg:generic/helm-chart/argo/argocd-applicationset` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `helm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `kubernetes.helm-chart.argo.argocd-applicationset.deprecated` |

## Sources

- [argo Helm chart index](https://argoproj.github.io/argo-helm/index.yaml) (accessed 2026-12-05)
- [argo/argocd-applicationset on Artifact Hub](https://artifacthub.io/packages/helm/argo/argocd-applicationset) (accessed 2026-12-05)

## Detected by

No built-in detector reads `helm-charts` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json).

## Related

### Same ecosystem

- [airbyte/airbyte Helm chart is deprecated](kubernetes.helm-chart.airbyte.airbyte.deprecated.html)
- [argo/argo Helm chart is deprecated](kubernetes.helm-chart.argo.argo.deprecated.html)
- [argo/argocd-notifications Helm chart is deprecated](kubernetes.helm-chart.argo.argocd-notifications.deprecated.html)
- [aws/csi-secrets-store-provider-aws Helm chart is deprecated](kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html)
- [bitnami/dokuwiki Helm chart is deprecated](kubernetes.helm-chart.bitnami.dokuwiki.deprecated.html)
- [bitnami/joomla Helm chart is deprecated](kubernetes.helm-chart.bitnami.joomla.deprecated.html)
- [bitnami/kubeapps Helm chart is deprecated](kubernetes.helm-chart.bitnami.kubeapps.deprecated.html)
- [bitnami/magento Helm chart is deprecated](kubernetes.helm-chart.bitnami.magento.deprecated.html)


## Data

This page is generated from [`registry/helm-charts.json`](https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json), rule `kubernetes.helm-chart.argo.argocd-applicationset.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html",
      "headline": "argo/argocd-applicationset Helm chart is deprecated — dates, impact, migration",
      "description": "The publisher marks the newest chart version (1.12.1) deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "helm-charts",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "argo/argocd-applicationset Helm chart is deprecated",
        "identifier": "pkg:generic/helm-chart/argo/argocd-applicationset"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "argo Helm chart index",
          "url": "https://argoproj.github.io/argo-helm/index.yaml"
        },
        {
          "@type": "CreativeWork",
          "name": "argo/argocd-applicationset on Artifact Hub",
          "url": "https://artifacthub.io/packages/helm/argo/argocd-applicationset"
        }
      ],
      "isBasedOn": "https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json",
      "publisher": {
        "@type": "Organization",
        "name": "Offing",
        "url": "https://velella.sh/offing"
      }
    },
    {
      "@type": "FAQPage",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/helm-chart/argo/argocd-applicationset?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/*. Source: argo Helm chart index (https://argoproj.github.io/argo-helm/index.yaml)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/helm-chart/argo/argocd-applicationset?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/helm-chart/argo/argocd-applicationset."
          }
        }
      ]
    }
  ]
}
</script>
