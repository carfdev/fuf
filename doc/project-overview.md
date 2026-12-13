# Project overview and agreed scope

**fuf is a planned Rust backend for a Swedish invoicing-without-a-company service.** The future operator is an aktiebolag (AB). It invoices in its own name, collects customer payments and pays participating individuals through payroll.

Status: **confirmed product scope, not implementation**. Baseline: 2026-12-10.

[Documentation index](README.md)

## People and parties

| Party | Role in the planned system |
| --- | --- |
| Platform company / AB | Contracting and invoicing company, employer and accounting entity. No company has been formed yet. |
| Invoicing user | An adult, at least 18, residing in Sweden; identifies with BankID and performs assignments for customers. |
| Customer / client | The party billed by the company for a user's assignment. The initial sketch calls this `Client`. |
| Operator | Administrative user handling routine review and operations within the approved permissions. |
| Principal Administrator | Administrative user with permission-management and sensitive-correction powers. |
| AB employee | A member of the company's own staff, whose payroll is separate from collection-funded user earnings. |
| Skatteverket | Tax authority; also the paying party for approved ROT/RUT claims. |

Do not infer that a participant's identity or current Swedish residence is proven merely because a personnummer exists. The exact residence-check workflow is [open](open-decisions.md#identity-and-administration).

## Primary business journey

1. A user's first verified BankID access creates a profile pending completion. The user completes the required profile and accepts the contract before invoicing.
2. The relevant agreement is linked to an assignment before the assignment is contracted with the customer.
3. The user creates a multi-line invoice, downloads its Swedish PDF and delivers it to the customer without prior administrative approval.
4. A confirmed, identified customer collection funds salary calculation. A partial collection funds only its corresponding amount, not the full invoice.
5. Approved recovery, commission and eligible reimbursements are handled in the agreed order; the remaining salary budget funds gross salary and employer contributions.
6. Withholding determines net salary. Approved receipt and mileage reimbursements are added to the payment.
7. The user can consult the payslip and download its Swedish PDF.

This outline intentionally omits calculation detail: [invoicing](invoicing-and-collections.md) and [user payroll](user-payroll-and-reimbursements.md) own those rules. A salary calculation, a transfer instruction and a completed transfer are different events; the precise technical state model is not yet fixed.

## MVP scope

| Area | Agreed scope | Detailed reference |
| --- | --- | --- |
| Identity and contracts | BankID, adult Swedish-resident users, contractual onboarding and immediate activation after required steps | [Identity and security](identity-security-and-integrations.md) |
| Invoicing | All eight sketch invoice types, multiple lines, Swedish PDFs, immutable issued invoices, soft deletion and administrative credit notes | [Invoicing](invoicing-and-collections.md) |
| Collections | Partial payments, overpayments, uncertain OCR review, EUR receipt amounts in SEK and recovery from later collections | [Collections](invoicing-and-collections.md) |
| User payroll | Collection-funded salaries, tiered commission, approved receipts and mileage, bonus accumulation and redemption | [User payroll](user-payroll-and-reimbursements.md) |
| ROT/RUT | Separate client and authority collections; internal claim rows; XML preparation and manual submission | [ROT/RUT](invoicing-and-collections.md) |
| Company accounts | Own-company manual and automatic accounting, year-end close, reviewed annual accounts and structured export | [Accounting](company-accounting-and-employees.md) |
| Staff payroll | Fixed monthly and hourly salaries, administrative hour entry, automatic supported absence calculations and approval gates | [Employees](company-accounting-and-employees.md) |
| Development integrations | Official BankID tests, local banking simulator and supported export/validation paths | [Integrations](identity-security-and-integrations.md) |

This is a broad financial-system MVP, not just invoice CRUD. None of these rows establishes that the feature has been implemented or that every underlying statutory rule has been selected.

## Implementation priority

The approved [feature implementation order](feature-implementation-order.md) delivers one feature at a time, prioritizing the user platform and avoiding dependencies on features not yet implemented. Accounting will be handled in an external platform in the meantime. Internal accounting, tax reporting and annual accounts remain planned scope, but are deferred rather than prerequisites for the initial user-platform delivery. This supersedes any reading of the scope table as requiring all areas in the first release; it is not production-readiness approval.

## Operating assumptions

- Approximately **30 active users and 80 invoices per month** in year one; the owner gave these as rough estimates, not limits or guarantees.
- Invoice and payslip PDFs are in **Swedish**. Other output languages are not decided.
- The AB's accounting year is planned as **1 January–31 December**; first-year incorporation dates remain unspecified.
- **K2 is provisional**, subject to confirming eligibility and suitable accounting treatment with an adviser.
- No production bank is selected. Development access must work without an existing company and require at most email/password registration for provider onboarding; banking therefore uses a local simulator.

## What this documentation does not select

Feature-first organization with clean architecture and four initial layer directories is selected; see [clean architecture per feature](feature-architecture.md). PostgreSQL is the selected relational database, starting with Docker for local development. The backend is asynchronous with SQLx and Tokio. The Rust framework, database schema, final Cargo crate boundaries and exports, deployment provider, API shapes, ID types, queues and file-storage service remain undecided. The original TypeScript sketch does not settle those choices.

No all-purpose payroll engine, arbitrary collective-agreement interpreter, live-bank compatibility or production tax compliance is implied. Supported labor rules must be expressly implemented and validated, and incomplete payroll inputs block approval and payment.

## How to resolve doubt

Use the [question index](README.md#find-the-answer-by-question), then the owning rule and [open decision](open-decisions.md). If a question concerns law or provider access, consult the linked [official source](sources.md) and current professional advice rather than promoting a planning preference to a legal fact.
