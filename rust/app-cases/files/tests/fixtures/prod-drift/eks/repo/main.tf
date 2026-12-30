resource "aws_eks_cluster" "main" {
  name    = "shop"
  version = "1.31"
}
