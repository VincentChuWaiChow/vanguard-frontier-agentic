# Confidence decision tree and regulatory context

Load when: choosing a confidence label or explaining CSRD, SEC and GHG Protocol context.

## Confidence label decision tree

1. Does the cloud provider publish a region-level carbon factor or API for this region and service?
   - Yes, and it was fetched this session → `vendor-published`
   - Yes, but the fetch failed or data is not current → proceed to step 2
2. Is Electricity Maps data available for the grid region, or is Cloud Carbon Footprint data available for this provider/region?
   - Yes → `third-party`
3. Fall back to IEA regional grid average emission factor or the provider's country-level average.
   - → `estimated`; state the factor used (e.g., `0.386 kgCO2e/kWh — IEA 2023 US average`)

## Regulatory context

- **CSRD (Corporate Sustainability Reporting Directive)**: requires disclosure of Scope 1, 2, and 3 emissions under ESRS E1. Cloud compute is typically Scope 2 (purchased electricity) and may contribute to Scope 3 Category 1 (purchased goods/services) for customers.
- **SEC Climate Rule**: requires material climate-related disclosures including Scope 1 and 2 emissions for large accelerated filers.
- **GHG Protocol**: defines market-based and location-based approaches for Scope 2. Both may be required; market-based is the default here.
