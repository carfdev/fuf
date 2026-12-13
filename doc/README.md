# Planning reference index

**This is the lookup entry point for the agreed product rules.** Baseline: 2026-12-10. These documents describe planned behavior, not implemented functionality or production readiness.

## Quick path

1. Read [the project overview](project-overview.md) for the business and scope.
2. Find your question in the table below and read the owning topic.
3. Check [open decisions](open-decisions.md) before turning a rule into code or a real-money operation.

## Find the answer by question

| I need to know… | Owning document |
| --- | --- |
| Who is the service for? What does the company invoice? | [Project overview](project-overview.md) |
| In what order should features be implemented, and why is accounting deferred? | [Feature implementation order](feature-implementation-order.md) |
| How is each feature structured, and what belongs in each layer? | [Clean architecture per feature](feature-architecture.md) |
| How will the API format successful, paginated, and error responses? | [API response conventions](api-response-conventions.md) |
| Which invoice types are in the MVP? Can a user edit or delete one? | [Invoicing and collections](invoicing-and-collections.md) |
| What happens after a partial payment or an overpayment? | [Invoicing and collections](invoicing-and-collections.md) |
| Why is there an invoice-like row ending in `(ROT)` or `(RUT)`? | [Invoicing and collections](invoicing-and-collections.md) |
| Who can issue a credit note? How does recovery from a later collection work? | [Invoicing and collections](invoicing-and-collections.md) |
| Is commission based on the invoice, a collection or a remaining balance? | [User payroll and reimbursements](user-payroll-and-reimbursements.md) |
| How do approved receipts and mileage affect gross and net salary? | [User payroll and reimbursements](user-payroll-and-reimbursements.md) |
| What happens when there is not enough money for all reimbursements? | [User payroll and reimbursements](user-payroll-and-reimbursements.md) |
| Where does the 10% bonus come from, and how is it redeemed? | [User payroll and reimbursements](user-payroll-and-reimbursements.md) |
| Does 31.42% apply to everyone? What about jämkning? | [User payroll and reimbursements](user-payroll-and-reimbursements.md) |
| Are the company's own employees paid from users' invoices? | [Company accounting and employees](company-accounting-and-employees.md) |
| When are monthly and hourly employees paid? Who enters their hours? | [Company accounting and employees](company-accounting-and-employees.md) |
| What happens if payroll data or labor rules are missing? | [Company accounting and employees](company-accounting-and-employees.md) |
| Does the MVP include accounting, K2 and annual accounts? | [Company accounting and employees](company-accounting-and-employees.md) |
| Is registration immediate? What must be accepted before an assignment? | [Identity, security and integrations](identity-security-and-integrations.md) |
| What does the first sign-in delivery include? | [First user access delivery](feature-implementation-order.md#first-user-access-delivery) |
| Can users change their bank account? What happens to payments in flight? | [Identity, security and integrations](identity-security-and-integrations.md) |
| How are Operator and Principal Administrator different? | [Identity, security and integrations](identity-security-and-integrations.md) |
| Who may read the audit trail? | [Audit trail access](identity-security-and-integrations.md#audit-trail-access) |
| Why a separate private administrative listener? Is VPN alone sufficient? | [Identity, security and integrations](identity-security-and-integrations.md) |
| Which services are real test integrations, exports or simulations? | [Identity, security and integrations](identity-security-and-integrations.md) |
| Has Lunar, Nordea or any other production bank been selected? | [Identity, security and integrations](identity-security-and-integrations.md) |
| What still needs a decision, source verification or professional review? | [Open decisions](open-decisions.md) |
| Where are the official sources, and when were they checked? | [Source register](sources.md) |
| What do personnummer, tjänsteställe, AGI or iXBRL mean? | [Glossary](glossary.md) |

## How to read and maintain these documents

| Label | Meaning |
| --- | --- |
| **Confirmed** | The owner chose this product behavior in planning. It is not evidence that the feature exists or that its legal treatment is valid. |
| **Provisional** | An explicit planning assumption, such as K2, still requires a named validation. |
| **Open** | No final policy or implementation detail was selected. Do not silently fill it in. |
| **Research** | An external-source finding as of the baseline date, subject to change and access restrictions. |
| **Historical sketch** | Earlier example content, not authority over a later confirmed decision. |

The owning topic is the detailed reference. This index and the root README only route readers; [open decisions](open-decisions.md) owns the pending-work register. Short rule IDs in topic documents make questions and future tests searchable.

When a decision changes:

1. Confirm the new scope with the owner if it is a business choice.
2. Change the owning topic and affected open-decision entry together.
3. Update links, examples and dependent rules; retain a short explanation of a material reversal.
4. Verify current official rules again before relying on tax, labor or provider information in production.

Do not treat an omitted feature as rejected, a proposed data shape as an approved schema, or this reference set as approval to implement unrelated functionality.

## Final decisions that supersede early interpretations

| Earlier interpretation | Current reference rule |
| --- | --- |
| Choose commission from the entire original invoice | Choose it per collection; approved recovery reduces both the base and the tier-selection amount. |
| All MVP bank operations must remain manual | The current MVP uses an automated local banking simulator. ROT/RUT submission remains a manual export/upload workflow. |
| Every salary always uses a 31.42% contribution | Select applicable contribution rules automatically; do not make the user choose a tax percentage. |
| A refundable amount is deducted from an old salary | The desired recovery route reduces a later collection before calculating a new salary; legal/accounting treatment is still pending. |
| Soft deletion cancels a fiscal invoice | It only changes visibility. Principal Administrator credit notes provide the separate correction workflow. |
| A ROT/RUT list row is a second fiscal invoice | It is an internal claim-linked record reusing the original document. |
| User earnings and staff payroll are the same process | User earnings depend on collections; the AB's own employee payroll has a separate monthly cycle. |

## Existing local material

`doc/entity-relationship-diagram/example.ts` was the starting sketch. It remains unchanged and intentionally ignored by Git. Its statuses, arrays, fields and tax variants are not a finalized persistence or API contract. New Markdown references in this directory are versioned; the old diagram and local tool metadata remain excluded.

[Back to the project README](../README.md)
