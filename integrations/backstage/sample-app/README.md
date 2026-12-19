# Offing Backstage sample

Zero-dependency demo of the lifecycle-risk cards. Use Node.js 22.18+ or 24+. From the Offing repository root (after `npm ci`, so Ajv is available for schema checks):

```bash
node integrations/backstage/sample-app/verify.ts
node integrations/backstage/sample-app/serve.ts
```

Then open http://127.0.0.1:4173/. Details and full Backstage install steps: [../README.md](../README.md).
