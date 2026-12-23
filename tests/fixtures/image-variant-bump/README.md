# Image variant bump samples

Base images on end-of-life releases, in a Dockerfile, a Compose file and a Kubernetes manifest. `offing fix` upgrades each one and keeps its variant. The files end in `.fixture` so that no scan of this repository reads them (decision 0027). To check that the upgraded images work, restore the names in a copy, apply the patches and build:

```bash
cp -r tests/fixtures/image-variant-bump /tmp/image-variant-bump
cd /tmp/image-variant-bump
for f in *.image.fixture; do mv "$f" "${f%.image.fixture}.Dockerfile"; done
for f in compose.yaml.fixture k8s/*.fixture; do mv "$f" "${f%.fixture}"; done
git init -q && offing fix --json | node -e 'for (const p of JSON.parse(require("fs").readFileSync(0)).patches) process.stdout.write(p.diff + "\\n")' | git apply
for f in *.Dockerfile; do docker build -f "$f" . ; done
docker compose run --rm web
```
