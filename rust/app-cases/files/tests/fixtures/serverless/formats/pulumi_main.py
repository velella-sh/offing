import pulumi_aws as aws

aws.lambda_.Function("api", runtime="python3.8")
aws.lambda_.Function("worker", runtime=aws.lambda_.Runtime.PYTHON3D7)
