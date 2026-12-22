# Logo Assets

Repo-local logo assets for documentation, catalogs, cards, and generated
marketplace materials.

## Structure

```text
assets/logos/
├── vanguard-frontier-agentic-logo.png
├── vanguard-frontier-agentic-logo.svg
├── cloud/
│   ├── aws/
│   │   ├── aws-cdnlogo.png
│   │   ├── aws-cdnlogo.svg
│   │   ├── aws-legacy-brandlogos.png
│   │   └── aws-legacy-brandlogos.svg
│   ├── azure/
│   │   └── azure.png
│   └── oci/
│       ├── oracle-cloud-infrastructure.png
│       └── oracle-cloud-infrastructure.svg
└── vendors/
    └── oracle/
        ├── oracle.png
        └── oracle.svg
```

## Project Logo

- `vanguard-frontier-agentic-logo.png` — the original 759×768 project logo.
  The large sizes of the Desktop's Windows icon (`tools/vfa-desktop/brand/vfa.ico`)
  are drawn from it.
- `vanguard-frontier-agentic-logo.svg` — a vector trace of the PNG without its
  footer line, 759×718. It is a traced approximation: fine detail and the
  background texture differ slightly from the PNG.

## Category Rules

- `cloud/<provider>/` — cloud platform or service logos, such as OCI, AWS,
  Azure, and Google Cloud.
- `vendors/<vendor>/` — company/vendor logos, such as Oracle, Microsoft,
  Amazon, Google, HashiCorp, and Kubernetes project owners.
- Prefer SVG for docs and generated cards when possible.
- Keep PNG fallbacks for tools that do not render SVG reliably.
- Use lowercase, hyphenated filenames.
- Prefix ambiguous provider logos with the provider slug, for example
  `aws-cdnlogo.svg`.
- Prefer stable Markdown-friendly names: no spaces, uppercase letters,
  underscores, parentheses, source-site prefixes, or random download suffixes.
- Preserve source files elsewhere; this folder contains curated copies for this
  repository.

## Markdown Examples

```markdown
![AWS logo](assets/logos/cloud/aws/aws-cdnlogo.svg)
![Azure logo](assets/logos/cloud/azure/azure.png)
![OCI logo](assets/logos/cloud/oci/oracle-cloud-infrastructure.svg)
![Oracle logo](assets/logos/vendors/oracle/oracle.svg)
```
