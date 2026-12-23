FROM node:20-alpine3.19
RUN apk add --no-cache curl && node --version
