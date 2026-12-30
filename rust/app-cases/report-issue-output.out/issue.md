## Possible false positive: `npm.package.request.deprecated`

Offing reported **request is deprecated** (high) for a declaration I believe is not affected.

### Finding

- Rule: `npm.package.request.deprecated`
- Detector: `npm`
- [..] (directories removed)
- Summary: request is declared in dependencies as 2.88.2; resolved: not found in a supported lockfile. The package is fully deprecated and no new changes are expected.

### Evidence the rule cites

- [request package deprecation notice](https://www.npmjs.com/package/request)

### Manifest excerpt (`package.json`, lines 6–10)

Only the lines around the finding are included; everything else was left out on purpose.

```
  },
  "dependencies": {
    "request": "2.88.2"
  }
}
```

### Why I think this is wrong

<!-- Describe what the declaration actually means. Nothing was sent automatically; review and edit this report before you open an issue. -->
