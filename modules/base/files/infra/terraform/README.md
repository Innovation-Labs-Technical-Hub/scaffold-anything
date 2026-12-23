# Terraform

One directory for each target the project is deployed to, such as `aws/` or
`onprem/`. Targets share nothing but modules, so that one can be changed or
removed without the others.
