# Nix and Bazel detector

Detector id: `nix-bazel` · Parser: `src/detectors/nix-bazel/parse.ts` · Rules: `registry/infrastructure.json` in [Ebb](https://github.com/velella-sh/ebb) · Fixtures: `tests/fixtures/nix-bazel/`

## What it reads

- `flake.lock`: the channel of each nixpkgs input the root flake declares (`nixos-YY.MM`, `nixpkgs-YY.MM-darwin`, `release-YY.MM`, or a channel tarball URL), including one reached through `follows`.
- `.bazelversion`: a release (`7.4.1`) or release line (`7.x`) on the first line.
- `MODULE.bazel`: the upper bound of `bazel_compatibility`. The newest major it still allows is judged.

## Rules

The NixOS channel and Bazel LTS rules cite the NixOS release announcements and the [Bazel support matrix](https://bazel.build/release).

## Limits

These produce no finding: `nixos-unstable` and inputs with no channel ref, nixpkgs that only a dependency uses, `latest`, `last_green`, release candidates and forks in `.bazelversion`, and a `bazel_compatibility` with no upper bound. A Bazel major without a rule is not reported. `.nix` sources are never evaluated.
