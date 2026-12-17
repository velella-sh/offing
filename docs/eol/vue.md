---
title: "Is Vue end of life? — versions, dates, sources"
description: "Some Vue releases are end of life. Vue 2 is end-of-life as of 2023-12-31. This page lists 2 reviewed lifecycle rules for pkg:npm/vue, with the status, date, and source for each."
permalink: "/eol/vue.html"
canonical_url: "https://velella.sh/offing/eol/vue.html"
---

# Is Vue end of life?

**Some Vue releases are end of life.** Vue 2 is end-of-life as of 2023-12-31. This page lists 2 reviewed lifecycle rules for `pkg:npm/vue`, with the status, date, and source for each.

Check a version:

```bash
offing check pkg:npm/vue
```

[All product answers](index.html)

| Rule | Status | Date | Affected versions | Sources |
| --- | --- | --- | --- | --- |
| [Vue 2 is end-of-life](../rules/npm.package.vue.eol-2.html) | End of life | 2023-12-31 | `vers:npm/>=2.0.0\|<3.0.0` | [Vue 2 LTS, EOL &amp; Extended Support](https://v2.vuejs.org/lts/), [Vue 3 Migration Guide](https://v3-migration.vuejs.org/), [Vue 3 Migration Guide: Migration Build](https://v3-migration.vuejs.org/migration-build.html), [Vue 3 Migration Guide: Breaking Changes](https://v3-migration.vuejs.org/breaking-changes/), [Vue 3 Migration Guide: Global API](https://v3-migration.vuejs.org/breaking-changes/global-api.html) |
| [vue majors 2 are deprecated](../rules/npm.package.vue.major-2.deprecated.html) | Deprecated | The source gives no day | `vers:npm/2.0.0\|2.0.1\|2.0.2\|2.0.3\|2.0.4\|2.0.5\|2.0.6\|2.0.7\|2.0.8\|2.1.0\|2.1.1\|2.1.2\|2.1.3\|2.1.4\|2.1.5\|2.1.6\|2.1.7\|2.1.8\|2.1.9\|2.1.10\|2.2.0-beta.1\|2.2.0-beta.2\|2.2.0\|2.2.1\|2.2.2\|2.2.3\|2.2.4\|2.2.5\|2.2.6\|2.3.0-beta.1\|2.3.0\|2.3.1\|2.3.2\|2.3.3\|2.3.4\|2.4.0\|2.4.1\|2.4.2\|2.4.3\|2.4.4\|2.5.0\|2.5.1\|2.5.2\|2.5.3\|2.5.4\|2.5.5\|2.5.6\|2.5.7\|2.5.8\|2.5.9\|2.5.10\|2.5.11\|2.5.12\|2.5.13\|2.5.14\|2.5.15\|2.5.16\|2.5.17-beta.0\|2.5.17\|2.5.18-beta.0\|2.5.18\|2.5.19\|2.5.20\|2.5.21\|2.5.22\|2.6.0-beta.1\|2.6.0-beta.2\|2.6.0-beta.3\|2.6.0\|2.6.1\|2.6.2\|2.6.3\|2.6.4\|2.6.5\|2.6.6\|2.6.7\|2.6.8\|2.6.9\|2.6.10\|2.6.11\|2.6.12\|2.6.13\|2.6.14\|2.7.0-alpha.1\|2.7.0-alpha.2\|2.7.0-alpha.3\|2.7.0-alpha.4\|2.7.0-alpha.5\|2.7.0-alpha.6\|2.7.0-alpha.7\|2.7.0-alpha.8\|2.7.0-alpha.9\|2.7.0-alpha.10\|2.7.0-alpha.11\|2.7.0-alpha.12\|2.7.0-beta.1\|2.7.0-beta.2\|2.7.0-beta.3\|2.7.0-beta.4\|2.7.0-beta.5\|2.7.0-beta.6\|2.7.0-beta.7\|2.7.0-beta.8\|2.7.0\|2.7.1\|2.7.2\|2.7.3\|2.7.4\|2.7.5\|2.7.6\|2.7.7\|2.7.8\|2.7.9\|2.7.10\|2.7.11\|2.7.12\|2.7.13\|2.7.14\|2.7.15\|2.7.16-beta.1\|2.7.16-beta.2\|2.7.16` | [vue official npm registry metadata](https://registry.npmjs.org/vue) |

## Data

This page is generated from the lifecycle registry (`registry/`), not written by hand. Regenerate it with `npm run build:answer-pages`. Each row links to the rule page and the authoritative source for that version.

<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "FAQPage",
  "@id": "https://velella.sh/offing/eol/vue.html#faq",
  "url": "https://velella.sh/offing/eol/vue.html",
  "mainEntity": [
    {
      "@type": "Question",
      "name": "Is Vue end of life?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Some Vue releases are end of life. Vue 2 is end-of-life as of 2023-12-31. This page lists 2 reviewed lifecycle rules for pkg:npm/vue, with the status, date, and source for each."
      }
    },
    {
      "@type": "Question",
      "name": "How do I check Vue?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Run offing check pkg:npm/vue."
      }
    },
    {
      "@type": "Question",
      "name": "Where do the Vue dates come from?",
      "acceptedAnswer": {
        "@type": "Answer",
        "text": "Each row links to a reviewed Offing rule and the authoritative sources for that version. The page is generated from the lifecycle registry."
      }
    }
  ]
}
</script>
