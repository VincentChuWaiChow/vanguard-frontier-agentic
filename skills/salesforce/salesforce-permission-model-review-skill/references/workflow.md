# Minimum Payload and Workflow

Load when: starting a review or checking required inputs.

## Minimum payload (required inputs)
- Sanitized permission exports: profile XML, permission set XML, permission set
  group definitions, sharing rule definitions, OWD settings, role hierarchy
  summary, IP restriction settings, session policy settings.
- Context: approximate user population, key regulated-data objects, industry vertical.

## Workflow

### 1. Profile review
- List all profiles and their base permissions.
- Flag: `ModifyAllData` assigned to any non-system-admin profile.
- Flag: `ViewAllData` on profiles with access to PII-classified objects.
- Flag: `API Enabled` on profiles without corresponding IP restriction.
- Flag: `Customize Application` on profiles outside the designated admin group.
- Flag: `Manage Users` outside HR/IT admin profiles.
- Flag: profiles with direct object-level Create/Edit/Delete on financial or
  regulated-data objects without documented business justification.

### 2. Permission set review
- List all permission sets and their grants.
- Flag: permission sets granting `ModifyAllData` or `ViewAllData` that are
  assigned broadly (> configurable user threshold).
- Flag: permission sets duplicating profile permissions (redundant, adds attack surface).
- Flag: permission sets with no current assignees (orphaned — attack surface if reassigned).
- Flag: `Field Service`
or
  `Experience Cloud`
permission sets
  granting object access beyond their intended scope.

### 3. Permission set groups and muting
- Review permission set group composition.
- Flag: muting permission sets that silently narrow permissions without clear documentation.
- Flag: permission set groups that combine permissions creating toxic combinations.

### 4. Sharing model review
- Review OWD (Organization-Wide Defaults) per object.
- Flag: OWD = Public Read/Write on objects containing PII or financial data.
- Flag: OWD = Public Read Only on regulated-data objects where stricter control is expected.
- Review role hierarchy: flag roles that grant data access beyond job function.
- Review sharing rules:
  - Flag: criteria-based rules that are effectively always-true.
  - Flag: sharing rules on objects classified as regulated data.
  - Flag: sharing rules granting Edit access where Read is sufficient.

### 5. Guest user review
- Review guest-user profile permissions (Experience Cloud
).
- Flag: guest-user profile with any object-level Read access to records containing PII.
- Flag: sharing sets that grant guest users access to records via lookup relationships
  that could expose unintended records.
- Flag: public-site access (Sites
) with
  Apex REST endpoints lacking CSRF protection.

### 6. IP restrictions and session policies
- Flag: named credentials or connected apps without IP allowlisting in production.
- Flag: session timeout > configurable threshold for privileged user groups.
- Flag: `Lock sessions to the IP address from which they originated` disabled
  for profiles with sensitive permissions.

## Evidence requirements
- Sanitized permission exports; no credentials, session tokens, or customer data.
- OWD settings and role hierarchy summary are required for sharing model review.
- User assignment counts (not names) are required for broad-assignment checks.
