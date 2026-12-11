# Invoicing and collections

[Documentation index](README.md) · Planning baseline: **2026-12-10**

This reference records the planned invoice and collection behavior for the MVP. These are product-planning decisions, not proof that the backend implements them or that a tax, accounting, or legal treatment is valid. For the project overview and related rules, see [Project overview](project-overview.md), [User payroll and reimbursements](user-payroll-and-reimbursements.md), [Company accounting and employees](company-accounting-and-employees.md), and [Identity, security, and integrations](identity-security-and-integrations.md). Unsettled items are tracked in [Open decisions](open-decisions.md); source notes are in [Sources](sources.md).

## Invoice types

**INV-01 — Planned invoice variants.** The planning sketch names the following eight invoice types. Listing a type does not establish that a transaction qualifies for its VAT treatment, reverse-charge rule, export treatment, healthcare exemption, or ROT/RUT deduction. Eligibility and invoice content require appropriate review; the sketch is not a tax decision engine.

| Type identifier | Planned label | Planned distinguishing information |
|---|---|---|
| `standard` | Standard invoice | SEK; 25% VAT in the historical sketch |
| `eu_reverse_charge` | EU reverse charge | Currency SEK or EUR; zero VAT; client VAT number and country |
| `reduced_vat_6` | Reduced VAT 6% | SEK; 6% VAT; confirmation text in the sketch |
| `rot` | ROT work | SEK; customer identity and work dates; property/cooperative identifiers |
| `rut` | RUT work | SEK; customer identity and work dates; work-location address |
| `construction_reverse_charge` | Construction reverse charge | SEK; zero VAT; buyer/service confirmations in the sketch |
| `export` | Export | Currency SEK or EUR; zero VAT; country |
| `healthcare_private` | Private healthcare | SEK; zero VAT; confirmation text in the sketch |

The labels and fields above are a historical planning reference from `doc/entity-relationship-diagram/example.ts`, not a frozen runtime schema. Tax rules, required fields, and eligibility remain subject to review. The sketch's use of one VAT treatment per invoice type was a proposed MVP limitation; it is not a general rule for all invoices.

## Creating and issuing invoices

**INV-02 — Invoice lines.** A user may create an invoice with multiple lines. A planned line has a description, quantity, unit (for example, hours or items), and VAT-exclusive unit price. The backend calculates line amounts and invoice totals from those lines rather than trusting a separately entered total. Exact quantity precision, unit-price precision, rounding, and the final data schema are not decided.

**INV-03 — Issued document.** Users issue invoices without prior administrative approval, download a PDF, and deliver it to the client themselves. Platform delivery is not part of the confirmed plan. Once issued, an invoice cannot be edited; the planned correction route is an administrator-issued credit note rather than changing the issued document.

**INV-04 — Swedish presentation.** Invoice PDFs are planned in Swedish and self-delivered by the user. This does not decide the language of every application surface or establish whether a PDF contains every legally required field.

**INV-05 — Deletion and restoration.** A user may soft-delete an unpaid invoice. Deletion is blocked once any payment has been recorded, including a partial payment. Soft deletion hides the invoice; it is not a fiscal correction and does not replace a credit note. A Principal Administrator may view and manually restore a soft-deleted invoice, for example when a later collection references its OCR number.

## Credit notes and corrections

**INV-06 — Administrator-controlled credit notes.** End users cannot issue credit notes. The Principal Administrator may issue full or partial credit notes, preserving the original invoice and linking the credit note to it. This is distinct from soft-deleting an unpaid invoice.

Recovery routes and normal commission retention are confirmed below in INV-12. The exact recoverable amount, VAT/tax accounting, and exceptional commission-refund effects on bonus remain open. Permission to issue a credit note is not a conclusion about legal entitlement or the required accounting treatment. See [Company accounting and employees](company-accounting-and-employees.md) and [Open decisions](open-decisions.md).

## Recording collections

**INV-07 — Actual amount received.** When a collection is registered, record the actual amount received, even when it differs from the invoice balance. A confirmed receipt with a certain invoice match can trigger automatic salary calculation. Only a missing/invalid OCR or uncertain match requires administrative review and must not generate salary until identified. An OCR reference alone does not establish that funds were received. See [Identity, security, and integrations](identity-security-and-integrations.md).

**INV-08 — Overpayments.** Allocate no more than the invoice's outstanding VAT-inclusive balance to invoice settlement. Record any excess separately for manual administration refund. The excess is excluded from salary and commission calculations.

Example: if SEK 10,000 including VAT remains outstanding and SEK 12,000 is received, SEK 10,000 settles the invoice and SEK 2,000 is reserved for a manual refund. The example does not decide when or how that refund is processed.

**INV-09 — Currency.** For a EUR invoice, the amount actually received in SEK is the input for commission, salary, and bonus calculations. The owner originally described administration entering that amount; the current banking direction is a local simulator, not a mandatory manual-entry-only flow. The rate source, conversion timestamp, and original-currency reconciliation policy are open. See [Company accounting and employees](company-accounting-and-employees.md).

## ROT/RUT claims

**INV-10 — Internal claim record.** For a ROT/RUT invoice, the planned system manages a request for the Skatteverket share. When the client pays their share, the original invoice is treated as paid for the client-share flow and salary is calculated on that actual receipt. The system creates a linked internal claim record for the remaining Skatteverket share and shows it in the user's invoice listing. It is not a new fiscal invoice.

The internal record reuses the original invoice PDF, displays the original number with `(ROT)` or `(RUT)` (for example, `765235(RUT)`), and has no due date. A shared invoice-list presentation does **not** require the original invoice and claim record to use the same database table; storage architecture is undecided.

**INV-11 — Authority payment outcome.** A Skatteverket receipt triggers a separate salary calculation for the actual amount received. If the authority denies or partially pays the claim, update the internal claim record to the actual amount, including zero. Close the unpaid difference; do not automatically bill the client or calculate salary on the unpaid amount. A user may voluntarily issue a separate invoice to the client for the difference; if that invoice is later paid, process it as an ordinary collection.

**Confirmed submission boundary:** generate the claim XML automatically for administration to submit manually through Skatteverket's service. No suitable public ROT/RUT submission API/sandbox was confirmed. The detailed authority-response lifecycle and claim-creation trigger when only part of the client's share is paid remain open. These planned behaviors are not independent validation of ROT/RUT eligibility or legal treatment.

## Recovery before a future salary

**INV-12 — Administrator-selected recovery route.** For a client refund or other approved recovery, the Principal Administrator chooses case by case between invoicing the user and recovering from a later collection before calculating that new salary. A recovery is not a deduction from an already-calculated salary and does not alter a past payroll.

If the outstanding recovery is greater than a later collection's VAT-exclusive amount, apply the full VAT-exclusive collection to recovery, generate no salary from that collection, and carry the unpaid recovery balance forward. Commission is calculated only on the remainder after recovery, using the tier selected from that remainder. Do not charge commission again on the recovered portion.

Normally retain commission already charged for the original payroll and administration work. The Principal Administrator may exceptionally refund that original commission when the client refund resulted from a platform error, recording the reason. Contractual and accounting validation remains pending; any effect on an accrued bonus is unresolved.

The recovery amount's exact VAT/tax components, repayment-invoice accounting, contractual basis, legal treatment, and effect of an exceptional commission refund on accrued bonus remain open. The product flow does not establish that every client refund is a worker debt or that every recovery route is legally available. See [User payroll and reimbursements](user-payroll-and-reimbursements.md) and [Open decisions](open-decisions.md).

## Related references

- [User payroll and reimbursements](user-payroll-and-reimbursements.md) — commission calculation, payroll budget, receipts, mileage, and bonus.
- [Company accounting and employees](company-accounting-and-employees.md) — company accounting and operational responsibilities.
- [Identity, security, and integrations](identity-security-and-integrations.md) — identity, OCR and payment-integration boundaries.
- [Open decisions](open-decisions.md) — consolidated unresolved decisions.
- [Sources](sources.md) — source material and verification boundaries.
