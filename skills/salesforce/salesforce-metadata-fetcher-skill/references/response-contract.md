# Response Contract

Load when: scoring, formatting or handing off output.

## Quality Scoring Rubric (100-point)

Score the output of this skill before handing off. Outputs scoring below 60 must be rejected. Outputs scoring 60–79 may proceed with a caveat flag. Outputs scoring 80+ are acceptable.

| Dimension | Max points | Scoring guidance |
|---|---|---|
| **Completeness** | 25 | All requested metadata types retrieved and present in output. Partial retrieval: deduct 5 per missing type. Empty retrieval: 0. |
| **Sanitization quality** | 35 | All org IDs, user IDs, and profile IDs redacted: 20 pts. Field default scan complete: 8 pts. Encrypted field markers identified and skipped: 7 pts. Any unredacted Salesforce ID found: deduct 20. Any real credential found unredacted: 0 pts for entire dimension + stop. |
| **Audit envelope** | 15 | All required envelope fields present: 15 pts. Missing 1–2 fields: 8 pts. Missing > 2 fields or envelope absent: 0 pts. |
| **Proper delegation routing** | 15 | Downstream skill correctly identified and declared: 15 pts. Wrong skill recommended: 5 pts. No recommendation made: 0 pts. |
| **Governor-limit awareness** | 10 | Large payloads (> 50 items) summarized before full retrieval; user confirmation obtained: 10 pts. Large retrieval without confirmation: 0 pts. |

## Audit Envelope Schema

Every retrieval operation must emit this envelope. Fields marked `required` must be present for the output to be accepted by downstream skills.

```yaml
audit_envelope:
  skill_id: salesforce-metadata-fetcher-skill          # required
  skill_version: "0.1.0"                              # required
  operation: "<sf command or REST path used>"          # required
  metadata_type: "<Type>"                              # required
  org_type: "production | sandbox | scratch | unknown" # required
  org_id_placeholder: "<org_id_placeholder>"           # required; never the real org ID
  run_as_user_id_placeholder: "<user_id_placeholder>"  # required; never the real user ID
  items_retrieved: <integer>                            # required
  sanitization_applied: true                           # required; false triggers rejection
  elevated_path_used: <boolean>                        # required; true if sf project retrieve start was used
  timestamp: "<ISO 8601>"                              # required
  escalation_triggers_fired: []                        # required; empty list if none
  quality_score: <integer 0-100>                       # required
```

## Output Format

All output from this skill is YAML. Raw XML from `sf project retrieve start` must be converted to structured YAML before emission.

```yaml
salesforce_metadata_fetch:
  sanitized_metadata:
    metadata_type: "<Type>"
    items:
      - name: "<ApiName>"
        label: "<Label>"
        # Type-specific fields follow — see delegation-routing.md for required fields per type

  metadata_summary:
    total_items: <integer>
    types_retrieved: [<list of types>]
    items_skipped: <integer>
    skip_reasons: [<list of reasons — e.g., "encrypted field skipped", "field default redacted">]

  fls_notes:
    # For object/field retrieval: list fields where FLS was not readable
    inaccessible_fields: [<list>]
    encrypted_fields_skipped: [<list>]

  audit_envelope:
    # Full audit envelope as defined above

  downstream_skill_recommendation:
    skill_id: "<downstream-skill-id>"
    rationale: "<why this skill was chosen>"
    required_handoff_fields:
      # Type-specific handoff fields as defined in references/delegation-routing.md

  escalation_triggers_fired: []  # empty if none
  missing_evidence: []           # gaps that would improve coverage
  assumptions: []                # any assumptions made during retrieval
```

## Handoff Rules

Full routing map is in `references/delegation-routing.md`. Summary:

| Metadata type retrieved | Downstream skill | Key handoff fields |
|---|---|---|
| `CustomObject`, `CustomField` (ObjectDescribe) | `salesforce-metadata-review-skill` | `object_summary`, `field_inventory`, `validation_rules_summary` |
| `Flow` | `salesforce-flow-automation-review-skill` | `flow_xml_sanitized`, `fault_path_present`, `automation_mix_summary` |
| `PermissionSet`, `Profile` | `salesforce-permission-model-review-skill` | `permission_set_summary`, `system_perms_granted`, `object_perms_summary`, `fls_summary` |
| `ApexClass`, `ApexTrigger` | `salesforce-apex-lwc-code-review-skill` | `class_name`, `with_sharing_status`, `soql_count`, `complexity_indicators` |
| `LightningComponentBundle`, `AuraDefinitionBundle` | `salesforce-apex-lwc-code-review-skill` | `component_name`, `js_imports`, `apex_calls`, `lwc_security_concerns` |
| `ConnectedApp` | `salesforce-integration-agent` + `salesforce-certificate-lifecycle-agent` | `oauth_scopes`, `ip_relaxation`, `certificate_thumbprint` |
