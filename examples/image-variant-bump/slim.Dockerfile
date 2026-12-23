FROM node:20-bullseye-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl && node --version
