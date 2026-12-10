# Principles and Relevant GCP Products

Load when: auditing against each WAF principle or naming GCP products that support it.

## Core Principles

### 1. Align Cloud Spending with Business Value
Ensure that every dollar of cloud spend can be traced to a business outcome. Use resource labels and billing hierarchies to attribute costs to teams, products, and value streams. Evaluate cloud ROI by comparing cost against delivered user value.
- Reference: https://cloud.google.com/architecture/framework/cost-optimization/align-cloud-spending-business-value

### 2. Foster a Culture of Cost Awareness
Embed cost accountability into engineering teams rather than treating it as a finance function. Provide developers with cost visibility for the resources they own, set team-level budgets, and include cost in architectural and code review decisions.
- Reference: https://cloud.google.com/architecture/framework/cost-optimization/foster-culture-cost-awareness

### 3. Optimize Resource Usage
Select and configure GCP resources to match actual workload requirements. Apply rightsizing recommendations, use Spot VMs for fault-tolerant workloads, migrate to serverless or managed services where appropriate, and enforce storage lifecycle policies to eliminate unnecessary retention costs.
- Reference: https://cloud.google.com/architecture/framework/cost-optimization/optimize-resource-usage

### 4. Optimize Continuously
Treat cost optimization as an ongoing discipline, not a one-time exercise. Establish regular review cadences, act on Recommender and Active Assist insights, track savings against baselines, and iterate on commitment strategies as workload patterns evolve.
- Reference: https://cloud.google.com/architecture/framework/cost-optimization/optimize-continuously

## Relevant GCP Products

### Visibility
- **Cloud Billing Reports** — spend dashboards, cost breakdowns, and trend analysis in the GCP Console
- **BigQuery Billing Export** — export detailed billing data to BigQuery for custom analysis and Looker Studio dashboards
- **Looker Studio** — visualization layer for billing data, enabling team-level and product-level cost dashboards
- **Billing Alerts and Budgets** — automated alerts when spend exceeds defined thresholds per project or billing account

### Automation and Recommendations
- **Recommender / Active Assist** — rightsizing recommendations for Compute Engine, Cloud SQL, GKE, and more
- **Cloud Hub Optimization** — centralized view of optimization opportunities across the organization
- **FinOps Hub** — GCP-native FinOps dashboard aggregating savings opportunities and commitment coverage
- **Billing Quotas** — enforce per-project API quotas to prevent runaway spend

### Efficient Infrastructure
- **Cloud Run / Cloud Run Functions** — serverless compute with per-request billing, eliminating idle compute costs
- **GKE Autopilot** — managed GKE mode with per-pod billing and automatic node rightsizing
- **Spot VMs** — preemptible compute at up to 91% discount for fault-tolerant batch and stateless workloads
- **Committed Use Discounts (CUDs)** — 1-year and 3-year resource-based or spend-based commitments for predictable discount
- **Cloud Storage Lifecycle Policies** — automatically transition or delete objects based on age, class, and access frequency

### Governance
- **Resource Manager (Org / Folder / Project)** — hierarchy for cost boundary enforcement and policy inheritance
- **Labels** — key-value tags on resources enabling cost attribution to teams, products, and environments
- **Organization Policy Service** — enforce label requirements, restrict resource types, and prevent cost-inefficient configurations
