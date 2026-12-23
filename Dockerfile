FROM node:24-trixie-slim@sha256:fc3d17e5f2086c620cceb5410af6a7b1e44e6e3079865fbd991101784c896fe6 AS build
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --ignore-scripts
COPY tsconfig.base.json tsconfig.json ./
COPY src ./src
COPY tools ./tools
COPY examples ./examples
# Test imports compiled by the shared TypeScript project.
COPY .github/scripts/install-published.ts ./.github/scripts/
COPY integrations/claude-code/pre-install-guard.mts ./integrations/claude-code/
COPY integrations/dependency-guard/guard.ts ./integrations/dependency-guard/
COPY tests ./tests
COPY benchmarks ./benchmarks
RUN npm run build
RUN npm prune --omit=dev --ignore-scripts

FROM gcr.io/distroless/nodejs24-debian13:nonroot@sha256:b8cec4b2f2126ff7bd034ec9ac207ffb3272667dfdc48376e3b035d3270549ba
WORKDIR /app
COPY --from=build /app/node_modules ./node_modules
COPY --from=build /app/dist/src ./dist/src
COPY package.json ./
COPY schemas ./schemas
WORKDIR /workspace
ENTRYPOINT ["/nodejs/bin/node", "/app/dist/src/cli.js"]
CMD ["--help"]
