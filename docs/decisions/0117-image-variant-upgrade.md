---
title: Keep the image variant when upgrading base images
---

# 0117. Keep the image variant when upgrading base images

**Status:** accepted

An upgrade to `node:22` for `node:20-alpine` would change the distribution, so
`offing fix` refused every suffixed tag, and it did not touch Compose files or
Kubernetes manifests.

- The fixer keeps the variant suffix. It reads Ebb's image variant table, and
  when the new release does not list that codename or Alpine minor, it moves to
  the next one the table lists. Debian images move to the vendor-recorded
  successor release.
- A distribution change can break system packages, so each one is reported.
  Patches in `offing.fix.v1` gain an optional `warnings` array. The field is
  additive; a strict validator holding the earlier schema rejects a plan that
  carries it.
- The `container` detector reads `containers[].image` and
  `initContainers[].image` in Kubernetes manifests, so the same rules and fixer
  apply there. Helm templates are not read.

[Container base images](../detectors/container.md)
