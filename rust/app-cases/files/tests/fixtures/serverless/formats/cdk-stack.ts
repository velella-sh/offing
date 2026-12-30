import * as lambda from "aws-cdk-lib/aws-lambda";
import { NodejsFunction } from "aws-cdk-lib/aws-lambda-nodejs";

const defaults = { runtime: lambda.Runtime.PYTHON_3_8 };

new NodejsFunction(this, "Api", { runtime: lambda.Runtime.NODEJS_14_X });
new lambda.Function(this, "Old", { runtime: new lambda.Runtime("ruby2.7") });
new lambda.Function(this, "Computed", { runtime: props.runtime });
new lambda.Function(this, "Env", { ...defaults, environment: { runtime: "nodejs12.x" } });
