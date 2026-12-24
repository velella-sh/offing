import * as aws from "@pulumi/aws";
import * as gcp from "@pulumi/gcp";

new aws.lambda.Function("api", { runtime: "nodejs14.x" });
new aws.lambda.Function("worker", { runtime: aws.lambda.Runtime.NodeJS12dX });
new gcp.cloudfunctions.Function("legacy", { runtime: "nodejs14" });
new gcp.cloudfunctionsv2.Function("next", { buildConfig: { runtime: "python38" } });
new aws.lambda.Function("computed", { runtime: `nodejs${major}.x` });
