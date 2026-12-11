# Measurement, Discount Rate and Modifications

Load when: you are measuring a lease, determining the IBR, or handling modifications and remeasurement.

## Part 3: Lease Measurement

### Initial Measurement

#### Lease Liability (both ASC 842 and IFRS 16)

Present value of lease payments not yet paid, discounted using:
- **Rate implicit in the lease** — if readily determinable; otherwise
- **Lessee's incremental borrowing rate (IBR)** — the rate a lessee would have to pay to borrow, over a similar term, with a similar security, in a similar economic environment, funds necessary to obtain an asset of similar value

**Lease payments included in the liability:**
- Fixed payments (less any lease incentives receivable)
- Variable lease payments that depend on an index or rate (initially measured using the index or rate at commencement date)
- Exercise price of a purchase option the lessee is reasonably certain to exercise
- Lease payments in an optional renewal period if reasonably certain to exercise
- Penalties for early termination if lease term reflects lessee exercising termination option

**Excluded from lease liability:**
- Variable payments based on performance or usage (expensed as incurred)
- Short-term and low-value lease payments (if exemption elected)

Source: ASC 842-20-30-5; IFRS 16.26–16.28

#### Right-of-Use (ROU) Asset

**Initial measurement** = Lease liability + lease payments made at or before commencement + initial direct costs + estimate of dismantlement/restoration costs (ASC 420 / IAS 37) – lease incentives received

Source: ASC 842-20-30-1; IFRS 16.24

### Subsequent Measurement

#### Lease Liability

- Increase carrying amount to reflect accretion of interest (effective interest method)
- Reduce carrying amount to reflect lease payments made
- Remeasure (see Part 5) when lease is modified or when certain events trigger reassessment

#### ROU Asset

| Classification | Depreciation Method | Period |
|---|---|---|
| Finance lease (ASC 842) | Straight-line (typical) unless another systematic method better represents the pattern of consumption | Shorter of lease term or useful life (if transfer of ownership or purchase option reasonably certain: useful life) |
| Operating lease (ASC 842) | Not separately depreciated — total lease cost allocated on straight-line basis; ROU asset is plugged | Over lease term |
| IFRS 16 (all leases) | Straight-line or another systematic method | Shorter of lease term or useful life (same ownership/purchase option rule as above) |

---

## Part 4: Discount Rate — Incremental Borrowing Rate (IBR) Determination

### IBR Factors (ASC 842-20-30-3 / IFRS 16.26)

The IBR must reflect:
1. **Credit quality** of the lessee entity
2. **Lease term** (duration of the obligation)
3. **Collateral** — security that would be provided in a borrowing (the leased asset is the natural proxy)
4. **Currency** of the lease payments
5. **Economic environment** (country/jurisdiction)

**Practical approaches commonly used:**
- Start from a risk-free rate (government bond), then add credit spread for lessee credit quality and a security adjustment
- Use quoted rates from the lessee's existing secured borrowings of similar maturity as a starting point
- Use market data from comparable secured borrowing facilities

**ASC 842 lessor-rate exception (private companies)**: A lessee that is not a public business entity may elect to use the risk-free rate as a practical expedient (elected by class of underlying asset). (ASC 842-20-30-3)

**IFRS 16 rate implicit in lease — when readily determinable**: The rate that causes the present value of lease payments plus the unguaranteed residual value to equal the fair value of the underlying asset plus initial direct costs of the lessor. (IFRS 16.A — Defined terms)

---

## Part 5: Lease Modifications and Remeasurement

### Modification vs. Remeasurement Trigger

| Event | ASC 842 Treatment | IFRS 16 Treatment |
|---|---|---|
| Change in scope or consideration not in original contract | **Modification** — evaluate as separate new lease or modification of existing | **Modification** — same approach |
| Index/rate change (CPI, LIBOR, etc.) | Remeasure at the next adjustment date using new index/rate | Remeasure at the next adjustment date |
| Reassessment of lease term (renewal/termination option) | Reassess if significant event or change in circumstances | Reassess when a significant event or change occurs |
| Purchase option reassessment | Reassess same events | Same |

### Modification Accounting (ASC 842-20-35-3; IFRS 16.44–16.46)

**Modification treated as a separate new lease if** both:
1. Modification grants the lessee an additional right of use not included in the original lease
2. Lease payments increase commensurate with standalone price

**Otherwise**: Modify the existing lease — remeasure the lease liability using a revised discount rate at the modification effective date; adjust the ROU asset.

**If modification decreases scope**: Recognize a gain or loss for the partial or full lease termination.

---
