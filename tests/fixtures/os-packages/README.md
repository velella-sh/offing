# Digest-pinned sample images

Package databases and `os-release` copied from public `linux/amd64` images. Nothing was run; the layers were
downloaded from the registry and these files were read out of them.

| Directory | Image | `linux/amd64` manifest digest |
|---|---|---|
| `debian` | `debian:12.0-slim` | `sha256:01bd742e2c269abf94e2fefb47b08b5b61c9a880b993417d23a1d0bd9fa60dc4` |
| `ubuntu` | `ubuntu:jammy-20240111` | `sha256:cb2af41f42b9c9bc9bcdc7cf1735e3c4b3d95b2137be86fd940373471a34c8b0` |
| `alpine` | `alpine:3.21.0` | `sha256:2c43f33bd1502ec7818bce9eea60e062d04eeadc4aa31cad9dabecb1e48b647b` |
| `ubi` | `registry.access.redhat.com/ubi9/ubi:9.4` | `sha256:970d60bb110b60c175f5b261596957a6c8ccfbd0b252d6a1d28b1655d25cb3a8` |

The `ubi` database is cut down to the `bash`, `openssl`, `tar` and `rootfiles` rows (the RPM headers are
unchanged), because the full one is 15 MiB.
It is committed as `ubi/rpmdb.sqlite.gz.base64`, since the repository holds no binary files.
