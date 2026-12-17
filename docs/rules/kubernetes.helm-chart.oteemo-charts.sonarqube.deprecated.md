---
title: "oteemo-charts/sonarqube Helm chart is deprecated — dates, impact, migration"
description: "The publisher marks the newest chart version (9.11.0) deprecated."
layout: doc
permalink: "/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html"
canonical_url: "https://velella.sh/offing/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html"
image: "/assets/og/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.svg"
review_date: "2026-12-05"
last_modified_at: "2026-12-05"
json_twin: "/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.json"
---

# oteemo-charts/sonarqube Helm chart is deprecated

**Deprecated.** The source gives no day. Source: [oteemo-charts Helm chart index](https://oteemo.github.io/charts/index.yaml).

Check a version:

```bash
offing check pkg:generic/helm-chart/oteemo-charts/sonarqube
```

The publisher marks the newest chart version (9.11.0) deprecated.

[Look up another package or runtime](../lookup/)

| | |
| --- | --- |
| Status | Deprecated |
| Severity | medium |
| Ecosystem | `helm-charts` |
| Component | `pkg:generic/helm-chart/oteemo-charts/sonarqube` |
| Affected versions | `vers:semver/*` |
| Date from the source | The source gives no day |
| Evidence last seen | 2026-12-05 |
| Reviewed | 2026-12-05 by codex-agent, drafted by the `helm-deprecated` importer |
| Review due | 2027-12-05 (365 days after the last review) |
| Rule ID | `kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated` |

## Sources

- [oteemo-charts Helm chart index](https://oteemo.github.io/charts/index.yaml) (accessed 2026-12-05)
- [oteemo-charts/sonarqube on Artifact Hub](https://artifacthub.io/packages/helm/oteemo-charts/sonarqube) (accessed 2026-12-05)

## Detected by

No built-in detector reads `helm-charts` declarations yet; the rule is data in the [lifecycle registry](https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json).

## Related

### Same ecosystem

- [airbyte/airbyte Helm chart is deprecated](kubernetes.helm-chart.airbyte.airbyte.deprecated.html)
- [argo/argo Helm chart is deprecated](kubernetes.helm-chart.argo.argo.deprecated.html)
- [argo/argocd-applicationset Helm chart is deprecated](kubernetes.helm-chart.argo.argocd-applicationset.deprecated.html)
- [argo/argocd-notifications Helm chart is deprecated](kubernetes.helm-chart.argo.argocd-notifications.deprecated.html)
- [aws/csi-secrets-store-provider-aws Helm chart is deprecated](kubernetes.helm-chart.aws.csi-secrets-store-provider-aws.deprecated.html)
- [bitnami/dokuwiki Helm chart is deprecated](kubernetes.helm-chart.bitnami.dokuwiki.deprecated.html)
- [bitnami/joomla Helm chart is deprecated](kubernetes.helm-chart.bitnami.joomla.deprecated.html)
- [bitnami/kubeapps Helm chart is deprecated](kubernetes.helm-chart.bitnami.kubeapps.deprecated.html)


## Data

This page is generated from [`registry/helm-charts.json`](https://github.com/velella-sh/offing/blob/main/registry/helm-charts.json), rule `kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated`, in the `ebb.registry.v2` format ([how rules are written](../RULES.md)). A CLE (ECMA-428) export is not published yet. The same facts are embedded in this page as schema.org structured data.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "TechArticle",
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html",
      "mainEntityOfPage": "https://velella.sh/offing/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html",
      "headline": "oteemo-charts/sonarqube Helm chart is deprecated — dates, impact, migration",
      "description": "The publisher marks the newest chart version (9.11.0) deprecated.",
      "inLanguage": "en",
      "dateModified": "2026-12-05",
      "keywords": [
        "deprecated",
        "helm-charts",
        "medium"
      ],
      "about": {
        "@type": "Thing",
        "name": "oteemo-charts/sonarqube Helm chart is deprecated",
        "identifier": "pkg:generic/helm-chart/oteemo-charts/sonarqube"
      },
      "citation": [
        {
          "@type": "CreativeWork",
          "name": "oteemo-charts Helm chart index",
          "url": "https://oteemo.github.io/charts/index.yaml"
        },
        {
          "@type": "CreativeWork",
          "name": "oteemo-charts/sonarqube on Artifact Hub",
          "url": "https://artifacthub.io/packages/helm/oteemo-charts/sonarqube"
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
      "@id": "https://velella.sh/offing/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html#faq",
      "url": "https://velella.sh/offing/rules/kubernetes.helm-chart.oteemo-charts.sonarqube.deprecated.html",
      "mainEntity": [
        {
          "@type": "Question",
          "name": "What is the lifecycle status of pkg:generic/helm-chart/oteemo-charts/sonarqube?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Deprecated. The source gives no day. Affected versions: vers:semver/*. Source: oteemo-charts Helm chart index (https://oteemo.github.io/charts/index.yaml)."
          }
        },
        {
          "@type": "Question",
          "name": "How do I check pkg:generic/helm-chart/oteemo-charts/sonarqube?",
          "acceptedAnswer": {
            "@type": "Answer",
            "text": "Run offing check pkg:generic/helm-chart/oteemo-charts/sonarqube."
          }
        }
      ]
    }
  ]
}
</script>
