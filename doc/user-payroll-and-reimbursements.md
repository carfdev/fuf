# User payroll and reimbursements

[Documentation index](README.md) · Planning baseline: **2026-12-10**

This reference describes the planned per-collection salary calculation and expense/mileage reimbursement flow. It is a planning baseline, not a payroll implementation or legal/tax validation. See [Invoicing and collections](invoicing-and-collections.md) for collection and recovery rules, [Company accounting and employees](company-accounting-and-employees.md), [Identity, security, and integrations](identity-security-and-integrations.md), [Open decisions](open-decisions.md), and [Sources](sources.md).

## Payroll is calculated per collection

**PAY-01 — Collection-triggered calculation.** Each confirmed, identified client collection triggers an independent salary calculation for the associated user. A partial invoice payment can therefore produce a separate salary. Commission is charged when issuing that salary, not when issuing the invoice. Calculation, salary issuance and transfer completion must not be conflated into an invented technical state model. Exclude VAT from the collection amount used as the salary and commission base.

For EUR invoices, use the amount actually received in SEK. The current banking direction is a local simulator; it supersedes the earlier manual-only entry assumption. Excess client payments are reserved for refund and excluded from salary and commission; see [INV-08](invoicing-and-collections.md#recording-collections).

## Commission tiers

**PAY-02 — Whole-base tier.** Choose one commission rate for the entire applicable VAT-exclusive collection base; the tiers are not marginal. When a recovery is taken first, subtract it before choosing the tier and calculating commission.

| Applicable collection base after recovery | Rate on the whole base |
|---:|---:|
| Below SEK 35,000 | 5.95% |
| SEK 35,000 to below SEK 100,000 | 3.95% |
| SEK 100,000 or more | 1.95% |

Example: SEK 37,000 excluding VAT less a SEK 7,000 recovery leaves a SEK 30,000 commission base. The selected rate is 5.95% on the full SEK 30,000. The recovered SEK 7,000 is not charged commission again. If recovery consumes the full collection, no salary is generated from it. Recovery routes and carry-forward are described in [INV-12](invoicing-and-collections.md#recovery-before-a-future-salary).

## Salary budget and gross-up

**PAY-03 — Budget variables.** Use the following values for an ordinary collection-funded salary calculation:

| Symbol | Meaning |
|---|---|
| `C` | Matched, allocated receipt amount excluding VAT, in SEK |
| `R` | Recovery applied before the new payroll calculation |
| `B` | Remaining commission base: `max(C - R, 0)` |
| `F` | Commission charged on the entire `B` at its selected tier |
| `E` | Selected approved receipts to reimburse now, including VAT |
| `V` | Eligible recoverable input VAT for those selected receipts |
| `M` | Selected eligible mileage reimbursement |
| `S` | Salary-cost budget after commission and reimbursements: `B - F - E + V - M` |
| `G` | Gross salary solved from the available salary-cost budget |

The planned budget equation is `S = B - F - E + V - M`. Reimbursements are paid in full for each selected receipt or trip, not proportionally. `V` is only VAT deemed eligible for recovery; no VAT pro-rating or eligibility algorithm has been decided. VAT evidence, expense review, and reimbursement selection are subject to the open implementation and accounting rules.

## Gross salary and withholding

**PAY-04 — Calculate gross salary from total employer cost.** Gross salary is the value `G` that satisfies:

```text
S = G + employer_contribution(G, age, payment_date, monthly_cumulative_amount)
```

The contribution function must account for the applicable rate and any relevant age/date/monthly-cumulative rules. It is not a universal fixed multiplier. A legacy planning calculation used `G = S / 1.3142` and net `= G * 0.7`; those figures are illustrative historical assumptions only, not a production rule or validated universal tax formula. No replacement numeric rounding or rate-preservation policy has been decided.

**PAY-05 — Withholding.** The planning default is 30% withholding for users with irregular payments. An administrator may record an official withholding-adjustment decision (`jämkning`) and use its prescribed amount/rate. Regular-payment tax-table treatment, evidence validation, validity periods, and other exceptions remain unresolved. Person identity or age alone does not determine every payroll exception.

For planning notation, `net salary = G - withholding`, and `total payout = net salary + E + M`. Reimbursements are added after net salary and are not multiplied by a salary factor in this expression. The applicable tax/contribution calculation and treatment need current source and professional validation before implementation.

## Expenses

**PAY-06 — Submission evidence and review.** An expense submission requires a receipt attachment in image or PDF form. This requirement applies to submission, not necessarily draft creation. File-size limits, accepted image formats, multiple attachments, and exact VAT eligibility rules are open.

An administrator reviews expenses. Rejected expenses expose a reason; the user can correct and resubmit them. Approval does not promise immediate payment if a collection cannot fund a full reimbursement.

**PAY-07 — Full, oldest-affordable reimbursement.** From each collection's available salary budget, reimburse the oldest-approved pending receipts that fit, each in full. If an older item does not fit, continue to the next item that can be reimbursed in full. Keep unfunded items pending while paying any otherwise-calculable salary without those items. A later collection from any invoice belonging to the same user may fund them.

This is the planned priority rule for selecting a subset; it does not mean all approved expenses must be funded together. Reimbursement of the receipt amount including VAT is offset by eligible recoverable input VAT only as represented by `V` in PAY-03; no pro-rata rule is specified.

## Mileage

**PAY-08 — Eligible trips and amount.** MVP mileage reimbursement is limited to administration-approved qualifying service trips in the user's own car, at SEK 2.50 per eligible kilometre. Administration checks the service-trip and tax-exemption eligibility before approval. A work-related trip is not automatically tax-exempt: the service-location test can distinguish a qualifying trip from a commute.

Eligible mileage is funded from collections, deducted from the salary-cost budget before gross salary is calculated, and added in full to net salary for total payout. Each selected trip is reimbursed in full; if it does not fit the current collection, it remains pending for a later collection, including one from another invoice belonging to the same user. Do not add VAT to the mileage amount.

Rejected trips expose a reason and may be corrected and resubmitted. Trip evidence and validation details, including the service-location check, are operational follow-ups rather than a blanket tax determination.

## Bonus

**PAY-09 — Accrual.** A bonus accrues when each client collection is confirmed, at 10% of the company commission charged on that collection. It accumulates as a bonus balance; it is not salary already available for withdrawal.

**PAY-10 — Redemption.** When the user requests redemption, the redeemed amount is paid through payroll as salary, without VAT and without an additional company commission on redemption. No administrative redemption-approval gate was selected. The planning rule is that the redeemed bonus funds total payroll cost, so gross salary must be solved against employer contributions rather than treating the bonus as a net amount. An earlier illustrative formula was `gross = redeemed bonus / 1.3142`, `net = gross * 0.7`; the fixed factor is not a validated universal rule and should not replace the contribution and withholding logic in PAY-04 and PAY-05.

The company advisor was reported by the user to have validated the arrangement; this is user-reported validation, not an independent review of contract, tax classification, or timing. Treatment of accrued bonus when original commission is exceptionally refunded remains open.

## Payslip and reporting

**PAY-11 — User-visible breakdown.** Users can view each payslip and download a Swedish PDF breakdown. The planned breakdown includes commission, gross salary, employer contributions, withholding, net salary, and reimbursements. Exact labels, rounding, correction history, and payroll reporting are not specified here.

## Related references

- [Invoicing and collections](invoicing-and-collections.md) — invoice collection, overpayment, claims, and pre-payroll recovery.
- [Company accounting and employees](company-accounting-and-employees.md) — company accounting and employment operations.
- [Identity, security, and integrations](identity-security-and-integrations.md) — identity and integration constraints.
- [Open decisions](open-decisions.md) — consolidated unresolved rules.
- [Sources](sources.md) — source notes, currentness, and validation limits.
