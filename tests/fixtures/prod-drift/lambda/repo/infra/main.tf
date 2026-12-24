resource "aws_lambda_function" "orders" {
  function_name = "orders"
  runtime       = "nodejs22.x"
}
