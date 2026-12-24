import type { AWS } from "@serverless/typescript";

const serverlessConfiguration: AWS = {
  service: "orders",
  custom: { runtime: "ruby2.7" },
  provider: { name: "aws", runtime: "nodejs14.x" },
  functions: {
    api: { handler: "src/api.handler", runtime: "python3.8" },
    worker: { handler: "src/worker.handler", runtime: process.env.RUNTIME },
  },
};

module.exports = serverlessConfiguration;
