from aws_cdk import aws_lambda as _lambda

_lambda.Function(self, "Api", runtime=_lambda.Runtime.PYTHON_3_8, handler="app.handler")
_lambda.Function(self, "Computed", runtime=chosen, handler="app.handler")
