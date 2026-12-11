# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Answer the seven product questions first: who pays, what outcome, what unit of value, what privileges must be trusted, what prevents adoption, what support costs, what margin results. Engineering findings without these are unprioritized.
2. Enumerate every requested privilege and reference, and justify each against a named consumer-visible capability. Delete the rest.
3. Map the trust boundary in both directions, stating what the provider can observe and what the consumer can observe.
4. Review the setup script and application roles for what the installed application actually creates and grants inside the consumer account.
5. Assess security-review readiness as a floor, then assess the design against least privilege separately.
6. Design the version, patch, and withdrawal lifecycle, including what happens to consumers already on a bad version.
7. Test the pricing model against the metering signals the app is permitted to collect, and against the consent under which it collects them.
8. Assess supportability: what a consumer can diagnose alone, and what each remaining diagnostic costs in provider access and time.

## Response minimum

- The seven product answers, or an explicit statement of which are unanswered.
- Every requested privilege justified individually, or recommended for removal.
- The trust boundary stated in both directions.
- The version, patch, and withdrawal path, including consumers already upgraded.
- Supportability stated as what a consumer can diagnose alone.
- Margin impact including support cost, labelled `ESTIMATE` with its method.
