---
name: kubernetes-allocation-report
description: Produce OpenCost-compatible namespace, pod, and workload cost allocation tables from user-supplied cluster shape data and public cloud pricing. Input is cluster topology provided by the caller; no cluster credentials or live API access are required or accepted. Output maps to FOCUS v1.2 columns.
allowed-tools: Read Grep Glob WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.2"
  updated: "2026-05-13"
  category: finops
  lifecycle: experimental
---

# Kubernetes Allocation Report

## Purpose

Generate an OpenCost-compatible cost allocation breakdown for Kubernetes workloads using cluster shape data supplied by the caller and live public cloud pricing. The output attributes cost by namespace, workload, and labeled team, following OpenCost allocation semantics and mapping to FOCUS v1.2 billing columns.

No cluster credentials are accepted. All pricing is fetched from public pricing APIs.

## When to use

Use this skill when:

- The user wants to understand how cluster spend is distributed across namespaces, workloads, or teams
- The user has pasted or attached a node SKU list, namespace inventory, pod resource requests, and runtime hours and wants a cost attribution table
- The user wants to compare allocation against actual billing to identify idle or unallocated cost
- The user wants output that maps to OpenCost allocation columns or FOCUS v1.2 columns for FinOps reporting

## Operating rules

- **No cluster credentials accepted.** No kubeconfig, bearer token, service account JWT, or cloud IAM credential is accepted or required. All cluster data is user-supplied in the prompt.
- **User-supplied input only.** The cluster shape (node SKU mix, namespace list, pod resource requests, runtime hours) is provided by the caller. This skill does not connect to the Kubernetes API server or any cloud billing API.
- **Fetch live node pricing.** Use WebFetch to retrieve current on-demand prices for the user-supplied node SKUs from the relevant cloud provider's public pricing API. Label fetched prices as `live-price` with source URL and ISO 8601 timestamp.
- **Provenance labels mandatory.** Every cost figure must carry one label:
  - `live-price` — price fetched from a public API within this session (include URL and timestamp)
  - `documentation-based` — price sourced from official documentation when live fetch failed (include URL)
  - `assumed` — price derived from analogous SKU or default ratio (state the assumption)
  - `excluded` — costs intentionally omitted from the allocation (e.g., data transfer, licensing); explain why
- **Request-based allocation by default.** Use pod resource requests (not live usage metrics) as the allocation numerator unless the caller explicitly provides usage data.
- **No credentials accepted.** No cloud credentials, billing account IDs, or tenant data accepted at any point.
- **FOCUS column mapping.** Map every allocation output to the corresponding FOCUS v1.2 columns as specified in the response shape below.
- **Load references only when needed.**

## References

Load these only when needed:

- [OpenCost to FOCUS column mapping](references/opencost-mapping.md) — how OpenCost allocation columns map to FOCUS v1.2 columns and where gaps exist.
- [Attribution workflow](references/attribution-workflow.md) — idle vs allocated vs unallocated cost, request-vs-usage allocation modes.
- [Required input and allocation methodology](references/input-and-methodology.md) - Load when: collecting cluster inputs or computing the allocation.
- [Response shape](references/response-shape.md) - Load when: shaping the allocation table and FOCUS metadata row.
