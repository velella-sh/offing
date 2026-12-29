# Nix and Bazel fixtures

| Directory | Case |
| --- | --- |
| `positive/` | An ended nixpkgs channel, an ended `.bazelversion`, and an ended `bazel_compatibility` upper bound |
| `zero/` | `nixos-unstable`, `latest`, a commented-out bound, and a bound with no upper end |
| `malformed/` | Truncated JSON, a release candidate, and an unterminated list |
