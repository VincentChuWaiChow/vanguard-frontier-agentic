# Adversarial Consolidation Scenarios

Load when: stress-testing a consolidation conclusion against adversarial scenarios.

## Part 9: Adversarial Consolidation Scenarios

### 9.1 M&A Closes Mid-Quarter-Close

**Scenario**: An acquisition closes on the 15th day of the third month of a quarter. The close cycle for Q3 is already in progress.

**Recommended workflow**:
1. **Quarantine the new entity**: Flag it as "provisional consolidation" in the consolidation system — prevents premature blending of incomplete data.
2. **Determine acquisition date** (ASC 805-10-25-6 / IFRS 3.9): The acquisition date is when the acquirer obtains control — typically the legal closing date.
3. **Include only post-acquisition date results**: Consolidated P&L includes the acquiree's results from the acquisition date only (ASC 805-10-45-2 / IFRS 3.B64).
4. **Fair value measurement period** (ASC 805-10-25-15 / IFRS 3.45): Up to one year from the acquisition date to finalize purchase price allocation — provisional amounts used in the first consolidation.
5. **Intercompany eliminations in the acquisition period**: Identify intercompany transactions between the acquirer and acquiree that occurred before the acquisition date — these are pre-acquisition and not eliminated in consolidation (the acquiree was not yet part of the group).

### 9.2 Cross-Border Intercompany Dispute — Two-Sided Matching Break

**Scenario**: The US parent records a €5.2M intercompany receivable from its German subsidiary. The German subsidiary records a €5.0M intercompany payable to the US parent. A €200K break exists.

**Investigation workflow**:
1. **Currency investigation**: Determine if the break is a FX translation difference. The US parent may have translated the original USD-denominated receivable at a different rate than the German subsidiary used to translate its EUR-denominated payable.
2. **Timing investigation**: Was the transaction recorded in the same period by both entities? Cross-border transactions often have a day's lag due to time zones.
3. **Dispute flag**: If neither FX nor timing explains the break, escalate to intercompany dispute resolution. Do not eliminate until the break is resolved — eliminate the agreed amount and leave the disputed amount as a reconciling item.
4. **Deferred tax impact**: If the break results in a permanent difference (dispute not resolved), consider whether a provision is needed.
5. **Standard reference**: ASC 810-10-45-1 (all intercompany balances eliminated) / IFRS 10.B86 — elimination requires both sides to agree.

### 9.3 Transfer Price Change Affecting Elimination

**Scenario**: A group changes its intercompany transfer pricing policy mid-year — moving from cost-plus 10% to cost-plus 15% for a major intercompany services arrangement.

**Recommended approach**:
1. **Version the elimination rules**: Create a new version of the intercompany elimination rule effective the date of the transfer price change. Apply the old rule to periods before the change and the new rule thereafter.
2. **Retroactive vs. prospective**: Determine whether the change is a new arrangement (prospective) or a restatement of prior period pricing (retroactive — requires re-opening prior period eliminations).
3. **Deferred tax recalculation**: The changed transfer price affects the temporary difference underlying the deferred tax on IC eliminations. Recalculate deferred tax asset/liability for each affected intercompany balance.
4. **Documentation**: Maintain the transfer pricing policy change documentation to support auditor inquiries and potential tax authority challenges.

---
