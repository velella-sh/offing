# Image variant bump samples

Base images on end-of-life releases, in a Dockerfile, a Compose file and a Kubernetes manifest. `offing fix` upgrades each one and keeps its variant. To check that the upgraded images work, apply the patches to a copy and build them:

```bash
cp -r examples/image-variant-bump /tmp/image-variant-bump
cd /tmp/image-variant-bump && git init -q && offing fix --json | node -e 'for (const p of JSON.parse(require("fs").readFileSync(0)).patches) process.stdout.write(p.diff + "\\n")' | git apply
for f in *.Dockerfile; do docker build -f "$f" . ; done
docker compose run --rm web
```
