# Feature implementation order

**Confirmed sequencing decision: implement one feature at a time, prioritizing the user platform.** Accounting will be handled in an external platform in the meantime; internal accounting remains planned scope, but is not an initial-release prerequisite.

Baseline approved: 2026-12-10. Initial user access sequence revised: 2026-12-13. This is an implementation sequence, not evidence of implemented behavior or production readiness.

[Documentation index](README.md) · [Project scope](project-overview.md) · [Open decisions](open-decisions.md)

## Approved order and rationale

| Order | Feature directory under `src/` | Why it comes here |
| --- | --- | --- |
| 1 | `audit` | Establish sensitive-operation recording from the beginning, without depending on other features. |
| 2 | `user` | Complete and test the independent invoicing-user core: stable `UserId`, profile, pending status, confirmed profile rules, and persistence. |
| 3 | `auth` | Use the existing `user` core to build invoicing-user registration and sign-in over HTTP with BankID in its official test environment. |
| 4 | `contracts` | Record contracts and versioned acceptance for identified users. |
| 5 | `clients` | Provide the customers that assignments and invoices will reference. |
| 6 | `assignments` | Link users, clients and contracts, all already available. |
| 7 | `invoices` | Implement ordinary invoicing, Swedish PDFs and credit notes using the preceding data. |
| 8 | `collections` | Record and allocate receipts against existing invoices, including partial payments, excess amounts and uncertain-match review. |
| 9 | `rot_rut` | Extend invoicing and collections with claims, internal records and XML export after both foundations exist. |
| 10 | `recoveries` | Handle recoveries linked to invoices and collections before calculating new payroll. |
| 11 | `commissions` | Calculate commission on the available collection base after recovery. |
| 12 | `expenses` | Support receipt submission and administrative review before incorporating reimbursements into payroll. |
| 13 | `trips` | Record and approve reimbursable trips before payroll calculation. |
| 14 | `user_payroll` | Combine collections, recoveries, commissions and reimbursements to calculate user salaries and generate Swedish payslips. |
| 15 | `payouts` | Manage transfers of already-calculated amounts and their outcomes, initially through the local banking simulator. |
| 16 | `bonuses` | Accrue bonus from commissions and redeem it through existing payroll and payout capabilities. |
| 17 | `dashboard` | Present actual invoice, collection, salary and bonus information without anticipating unavailable features. |
| 18 | `employees` | Manage the AB's own staff after the principal user journey is available. |
| 19 | `employee_payroll` | Calculate staff payroll separately from user payroll, using existing employee records and payout execution. |
| 20 | `accounting` | Implement internal accounting after the movements it must account for exist; use the external platform in the meantime. |
| 21 | `tax_reporting` | Prepare reports and exports from available payroll and accounting data; handle reporting externally while this feature is deferred. |
| 22 | `annual_accounts` | Prepare closing and annual accounts using accounting data and the year's tax adjustments. |

## First user access delivery

Steps 2 and 3 form the first user access delivery, in that order:

1. Complete and test the `user` core before starting `auth`. Implement and verify the profile behavior and rules already agreed, without requiring BankID, an HTTP endpoint, or contract acceptance to test the core.
2. Connect `auth` to that core and verify registration and repeat sign-in through HTTP without building a frontend.

Integrate flows that need another feature once that feature is available: activation requires contract acceptance, and confirming a payout-account change requires fresh BankID authentication. The core does not settle unresolved profile or eligibility rules. See [Identity and activation](identity-security-and-integrations.md#user-identity-and-activation) and [open identity decisions](open-decisions.md#identity-and-administration).

Administrative authentication is designed separately. This delivery does not expose administrative operations or audit reads.

## Dependency rule

Each feature must work with the features already implemented. Later features add their integration when they are implemented; an earlier feature must not require a call to an unavailable later feature.

For example, collection recording initially works without calling an unimplemented payroll feature. Collection-triggered payroll is connected when `user_payroll` is implemented. Likewise, ROT/RUT extends ordinary invoicing at step 9, and bonus redemption extends payroll at step 16. These intermediate stages do not represent the complete planned financial workflow.

`shared` is not a feature or a separate delivery step. Add only common elements that implemented features actually need, rather than speculative infrastructure.

Each feature and `shared` initially use `domain`, `application`, `infrastructure` and `presentation`. See [clean architecture per feature](feature-architecture.md) for layer responsibilities and dependency direction; unused layers may be removed later.

This order does not select final crate APIs, dependency wiring, database schemas or transactional boundaries. It does not merge user payroll and staff payroll, grant staff-payroll permissions or authorize production banking.

## Deferred accounting and unresolved decisions

The external accounting platform is the interim operating approach, not a cancellation of the planned internal accounting, reporting or annual-accounts features. No external provider or integration is selected by this decision. See [company accounting](company-accounting-and-employees.md#company-accounting).

Deferring internal features does not remove accounting or reporting obligations. This sequence alone is not approval for live operation. Development banking remains the local simulator.

Pending financial, labor and technical decisions must be resolved before implementing the affected behavior. The [open-decision register](open-decisions.md) remains authoritative for those gates; an implementation position does not resolve them.
