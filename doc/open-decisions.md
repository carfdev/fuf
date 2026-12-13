# Open decisions and validation gates

**These items are not approved implementation defaults.** The product direction is documented; the details below still require owner decisions, technical evidence or professional validation before the affected behavior is finalized.

Baseline: 2026-12-10. [Documentation index](README.md)

## How to use this register

Read the owning topic before resolving an item. Mark a change confirmed only after the relevant decision or evidence exists. These are unresolved requirements, not a new backlog authorized for implementation.

## Money and user payroll

| ID | Open point | Why it matters / owning topic |
| --- | --- | --- |
| O-M01 | Monetary representation, line/tax/commission rounding and reconciliation tolerance | Exact examples must not silently establish a rounding policy. [User payroll](user-payroll-and-reimbursements.md) |
| O-M02 | Tax allocation for partial collections, especially multi-line ROT/RUT components | Do not assume every collection can always be divided by one VAT factor. [Invoicing](invoicing-and-collections.md) |
| O-M03 | Input VAT eligibility and receipt validation by expense and assignment tax treatment | Approval alone does not establish that all receipt VAT can be reclaimed. The formula uses eligible VAT, not every displayed VAT amount. [User payroll](user-payroll-and-reimbursements.md) |
| O-M04 | Complete contribution rules, yearly maintenance, non-age exceptions and monthly contribution accumulation | Personnummer-derived age is an input, not a complete tax rule engine. General 31.42% is not universal. [User payroll](user-payroll-and-reimbursements.md) |
| O-M05 | Regular-payment tax tables, evidence and validity of jämkning, rule-version/history mechanics | Baseline 30% for irregular invoicing-user salaries is not a blanket rule for regular staff payroll. [User payroll](user-payroll-and-reimbursements.md), [employees](company-accounting-and-employees.md) |
| O-M06 | Bonus redemption amounts/minimums, approval/payment timing and bonus changes when commission is exceptionally refunded | Do not invent forfeiture, automatic recovery of redeemed bonus, or a new commission. [User payroll](user-payroll-and-reimbursements.md) |
| O-M07 | Exact affordability calculation and equal-approval-time tie-breaking across receipts and trips | Oldest affordable approved items are paid in full; the specific algorithm and budget feasibility still need executable examples. [User payroll](user-payroll-and-reimbursements.md) |

## Invoices, claims and recovery

| ID | Open point | Why it matters / owning topic |
| --- | --- | --- |
| O-I01 | Invoice number/OCR generation, sequence scopes, issue trigger, draft lifecycle and exact status transitions | The sketch's field names and status union are not the finished fiscal lifecycle. [Invoicing](invoicing-and-collections.md) |
| O-I02 | Detailed tax eligibility, required evidence and legal treatment for all eight invoice types | Inclusion in MVP does not validate every invoice variant or existing sketch VAT restriction. [Invoicing](invoicing-and-collections.md) |
| O-I03 | One shared VAT treatment per invoice | The owner preferred this and it was recommended as a product limit; confirm the precise supported combinations before implementing validation. [Invoicing](invoicing-and-collections.md) |
| O-I04 | ROT/RUT claim creation when the client pays only part of their required share; claim calculations and deadlines | The approved flow describes payment of the client share, not every partial-client case. [Invoicing](invoicing-and-collections.md) |
| O-I05 | What amount is recoverable after a client refund, including VAT, salary taxes, contributions and accounting classification | The two recovery routes are approved product intent, not a validated debt/tax model. A client refund is not automatically a salary overpayment. [Invoicing](invoicing-and-collections.md) |
| O-I06 | Contractual/legal treatment of recovery from a later collection and invoices issued to the user | Preserve the before-new-payroll distinction; do not declare it lawful or unlawful merely from calculation order. Professional review is required. [Invoicing](invoicing-and-collections.md) |
| O-I07 | Recovery priority relative to bonus redemption and reimbursement, related evidence, disputed recoveries and exceptional fee refund effects | Only the collection-before-new-commission/salary order and insufficient-collection carryover are settled. [Invoicing](invoicing-and-collections.md), [user payroll](user-payroll-and-reimbursements.md) |
| O-I08 | Currency conversion, original-currency settlement and foreign-exchange accounting | The actual received SEK amount is the agreed payroll input for EUR invoices; an exchange-rate policy is not yet defined. [Invoicing](invoicing-and-collections.md) |

## Identity and administration

| ID | Open point | Why it matters / owning topic |
| --- | --- | --- |
| O-A01 | Current residence proof, identity edge cases and contract content/acceptance mechanism | BankID identification does not itself settle every eligibility or contractual question. [Identity](identity-security-and-integrations.md) |
| O-A02 | Required profile details, bank-account validity/ownership checks and payout-change audit/notification details | Email and phone are deferred to profile completion; neither is required for initial BankID registration. Direct updates plus fresh BankID and in-flight payment protection are confirmed; additional checks are not selected. [Identity](identity-security-and-integrations.md) |
| O-A03 | Concrete VPN/tunnel setup, administrative authentication/MFA and account bootstrap/recovery | Private listener and individual access are approved. Administrative sign-in is designed separately from invoicing-user access and is not planned to use BankID; its method is open. Audit reads are restricted to the Principal Administrator and must not be exposed until authentication and authorization exist. No provider, deployment or server access is authorized by the documentation. [Administrative access](identity-security-and-integrations.md#administrative-access-model) |
| O-A04 | Complete permission matrix for accounting, employee payroll approval and exceptional payment operations | Two roles are agreed; do not silently give every financial permission to Operator or equate app roles with legal signatories. [Security](identity-security-and-integrations.md) |
| O-A05 | Receipt file limits/types, secure retention, access rules, duplicates and audit-retention requirements | Image/PDF evidence and rejection/resubmission are agreed, not a file-storage implementation or retention schedule. [User payroll](user-payroll-and-reimbursements.md) |
| O-A06 | Invoicing-user session design and sign-in endpoint contracts; linking and recovery for future alternative methods | The first delivery is BankID over HTTP without a frontend. Future alternative methods may only sign in to already verified accounts. The web framework remains open under O-T03. [Sign-in methods](identity-security-and-integrations.md#user-identity-and-sign-in-methods) |

## AB accounts and own employees

| ID | Open point | Why it matters / owning topic |
| --- | --- | --- |
| O-C01 | K2 eligibility, accounting method, chart of accounts, posting rules, VAT/AGI/corporate-return reporting and opening balances | Full internal accounting remains planned scope but is deferred; accounting and deferred reporting will be handled externally in the meantime. No external provider, handoff process, posting map or filing scope beyond the recorded exports has been selected. These decisions remain open despite the approved [implementation order](feature-implementation-order.md). [Accounting](company-accounting-and-employees.md) |
| O-C02 | Annual-report contents, taxonomy/version, signatories, first financial year and finalization/correction workflow | Human review is required. iXBRL generation is not proof of accepted filing. [Accounting](company-accounting-and-employees.md) |
| O-C03 | Employment contracts, collective agreement, pension/insurance and precise vacation/sickness/absence rules | Convention is undecided. Only explicitly implemented and validated rules may calculate payroll. [Employees](company-accounting-and-employees.md) |
| O-C04 | Reporting cutoff, starts/leavers, adjustments and exact Swedish working-day/bank-day calendar | Payday 25 and previous working day are confirmed, but detailed holiday/calendar mechanics are not. [Employees](company-accounting-and-employees.md) |

## Integrations and engineering

| ID | Open point | Why it matters / owning topic |
| --- | --- | --- |
| O-T01 | Production bank choice, access contracts, OCR feed reliability and signing/approval requirements | Neither Nordea nor Lunar is adopted. The simulator tests internal flows, not a bank contract. [Integrations](identity-security-and-integrations.md) |
| O-T02 | BankID test setup, export validation fixtures and AGI/Bolagsverket test-access eligibility without a company | Verify each service separately; generic sandbox availability is not service-specific access proof. [Integrations](identity-security-and-integrations.md) |
| O-T03 | Database schema and migrations; framework and API; transactional boundaries, idempotency, payment retry and reconciliation design | PostgreSQL is selected, starting with Docker for local development. The backend is asynchronous with SQLx and Tokio. The business correction target is confirmed in [audit rules](identity-security-and-integrations.md#administrative-roles); the [audit schema](../migrations/0001_create_audit_entries.sql) and [initial user schema](../migrations/0002_create_users.sql) are defined, while application roles and the remaining schema and migration work stay open. Rust and [clean architecture per feature](feature-architecture.md) are selected: four initial layers for features and shared; application `repositories/` abstractions and `use_cases/`; infrastructure `mappers/` and repository `implementations/`; a flat domain initially starting with one entity file where needed; feature-specific presentation subdirectories determined by actual external dependencies; dependency-free inner layers; layer-restricted imports; small files with explicit responsibility names; object-oriented design; root `bootstrap/` composition. Application-owned repositories supersede the earlier domain-owned convention. The initial root Cargo package exposes implemented feature modules under `src/` through `src/lib.rs`. The [JSON response shapes and field casing](api-response-conventions.md) are confirmed. The framework, endpoint contracts, HTTP status mapping, cursor serialization, presentation packages/layouts, final Cargo crate boundaries, exact cross-feature contracts and executable wiring remain open. [Overview](project-overview.md) |
| O-T04 | Notifications, UI language, other PDF/report languages, backups and production operational controls | Only Swedish invoice/payslip PDFs are an explicit language decision. No complete deployment or notification policy has been agreed. [Overview](project-overview.md) |

## Production boundary

No company exists yet and no real-money operation has been authorized. Confirmed product scope, source research, generated documents, validation of a test file and an approved simulated payment are different evidence levels. None substitutes for required company formation, contracts, professional validation, representative signatures or provider access.
