# Mapping behavior and response shape

Load when: mapping a billing row to FOCUS columns or shaping the response.

## Mapping behavior

### Step 1: detect vendor

Identify the billing format from the column names present in the input header:
- AWS CUR: columns include `lineItem/UsageType`, `lineItem/ProductCode`, `lineItem/BlendedCost`, `lineItem/UnblendedCost`
- Azure Cost Management: columns include `CostInBillingCurrency`, `ResourceType`, `SubscriptionId`, `MeterName`
- GCP Billing Export: columns include `service.description`, `sku.description`, `cost`, `usage.amount`, `project.id`
- OCI: columns include `currency/currencyCode`, `cost/myCost`, `service/serviceName`, `product/resourceName`

If the vendor cannot be identified from column names, ask one clarifying question.

### Step 2: apply vendor-specific mapping

Load the relevant mapping section from references/vendor-mapping.md for the detected vendor, then produce FOCUS v1.2 output columns.

### Step 3: flag gaps

For any required FOCUS v1.2 column that cannot be populated, include a gap note:

```
<FocusColumn>: null
  Reason: <why this column cannot be populated from <vendor> billing data>
  Resolution: <where in the vendor's billing config this data can be enabled, if known>
```

## Response shape

Return:

1. Detected vendor and input format.
2. FOCUS v1.2 normalized row(s) in JSON object format.
3. Provenance label for each column value.
4. Gap summary table listing columns set to null and resolution notes.
5. FOCUS version declared: `1.2`.

Example output structure:

```json
{
  "FocusVersion": "1.2",
  "ProviderName": "Amazon Web Services",
  "PublisherName": "Amazon Web Services",
  "ServiceCategory": "Compute",
  "ServiceName": "Amazon EC2",
  "ChargeCategory": "Usage",
  "ChargeDescription": "...",
  "ChargeFrequency": "Usage-based",
  "BillingPeriodStart": "2026-04-01T00:00:00Z",
  "BillingPeriodEnd": "2026-05-01T00:00:00Z",
  "BilledCost": 42.50,
  "BilledCurrency": "USD",
  "EffectiveCost": null,
  "ListCost": null,
  "ContractedCost": null,
  "ResourceId": "i-0abc1234def567890",
  "ResourceName": null,
  "SkuId": "RunInstances:0014",
  "SkuPriceId": null,
  "Region": "us-east-1",
  "AvailabilityZone": "us-east-1a",
  "Tags": {}
}
```

Each field in the output is annotated with its provenance label in the gap summary.
