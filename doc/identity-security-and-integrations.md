# Identity, security, and integrations

[Documentation index](README.md) · Baseline: 2026-12-10

This document records planned identity, administrative access, and third-party integration boundaries. It is planning scope only: no production provider, credentials, legal clearance, security implementation, or real-money capability is established here.

Related: [Documentation index](README.md) · [Project overview](project-overview.md) · [Open decisions](open-decisions.md) · [Sources](sources.md) · [Glossary](glossary.md) · [Company accounting and employees](company-accounting-and-employees.md) · [Invoicing and collections](invoicing-and-collections.md) · [User payroll and reimbursements](user-payroll-and-reimbursements.md)

## User identity and activation

| ID | Status | Planning rule |
|---|---|---|
| SEC-01 | Confirmed scope | Eligible users are adults aged 18 or older who reside in Sweden. How current residence is verified remains open. |
| SEC-02 | Confirmed scope | BankID is the only method in the first delivery for invoicing-user registration and sign-in. Use the official BankID test environment for development. |
| SEC-03 | Confirmed onboarding | The first verified BankID access creates a profile pending completion. Email and phone belong to profile completion, not initial registration. Preserve the accepted contract version, acceptance time, and user identity when the applicable contract is accepted. |
| SEC-04 | Confirmed onboarding | Link each assignment to the relevant agreement before contracting that assignment with the client. |
| SEC-05 | Confirmed activation | A pending user may sign in but may not invoice. Activate the user immediately after the required profile and contract steps are complete. Do not add an administrative activation gate. |
| SEC-06 | Open verification detail | Supported identity edge cases and the mechanism for proving current Swedish residence are not defined. BankID identity verification alone does not settle the current-residence check. Tax-residency criteria were not separately selected. |
| SEC-07 | Open legal validation | Contract wording and the legal sufficiency of the acceptance process require adviser validation; retaining an acceptance record does not itself establish legal sufficiency. |

BankID's documented test environment is distinct from a bank's banking-integration qualification or certificate requirements. Do not conflate BankID test certificates with certificates required by banking APIs. See [BankID: environments](https://www.bankid.com/utvecklare/guider/teknisk-integrationsguide/miljoer).

### User identity and sign-in methods

- `user` owns the invoicing-user record, including its stable internal `UserId`, profile contact details, and `personal_identity_number`. This field represents the Swedish personal identity number (*personnummer*) only; it is not the internal account ID.
- The user domain accepts a UUID v4 as `UserId` and checks the 12-digit Swedish identity number's calendar date and check digit. Optional contact details must use an unquoted ASCII email address with a DNS-style domain or a phone number in compact international form (`+` followed by digits), respectively. These local checks do not prove assignment, ownership, or reachability.
- `auth` owns sign-in method associations and sessions, referencing the invoicing user by `UserId`. A repeat BankID sign-in must resolve to the existing user without creating another profile.
- Future alternative sign-in methods such as email, SMS, or social sign-in may only sign in to a previously verified account. They do not start registration. No additional method is selected for the first delivery.

The [first user access delivery](feature-implementation-order.md#first-user-access-delivery) completes and tests the independent `user` core first, then connects BankID registration and sign-in and verifies them over local HTTP, without a frontend. Exact session and endpoint contracts remain [open](open-decisions.md#identity-and-administration).

## Payout account changes

| ID | Status | Planning rule |
|---|---|---|
| SEC-08 | Confirmed | A user may change their own salary-payout bank account without administrative approval. |
| SEC-09 | Confirmed control | Require fresh BankID authentication to confirm every payout-account change, even if the user has an active session. |
| SEC-10 | Confirmed boundary | A new account applies only to payments not yet sent. Payments already sent or in process keep their original destination and must not be rerouted. |

This change flow concerns user salary payouts. It does not by itself define the AB's employee-payroll payment controls; see [Company accounting and employees](company-accounting-and-employees.md).

## Administrative access model

| ID | Status | Planning rule |
|---|---|---|
| SEC-11 | Confirmed boundary | Administrative endpoints use a private, server-local entry point separate from the public API. Example ports `127.0.0.1:3000` and `127.0.0.1:5000` are illustrative, not fixed framework or port requirements. |
| SEC-12 | Confirmed boundary | Do not route administrative endpoints through the public listener, domain, or public reverse-proxy paths. A different port or absent domain alone is not an isolation control. |
| SEC-13 | Confirmed access policy | Administrative access is through a VPN with individual accounts and a second factor, not public registration or a shared root account. |
| SEC-14 | Open mechanism | A loopback-only listener is not reachable directly by a remote VPN client. A private tunnel or relay is needed, but the concrete mechanism remains undecided. |
| SEC-15 | Confirmed control | Check permissions per operation and retain an administrative audit trail. Audit history must not be erasable by application roles; corrections record actor and reason. |
| SEC-16 | Not selected | Device certificates or mutual TLS are not approved requirements. Do not treat either as a selected control. |

Administrative sign-in is outside the first user access delivery and is not planned to use BankID. The direction is to keep administrative accounts separate from invoicing-user accounts, even when both belong to the same person. An invoicing-user session does not grant administrative access. The administrative sign-in method and account lifecycle remain [open](open-decisions.md#identity-and-administration).

### Administrative roles

| Role | Confirmed planned responsibilities |
|---|---|
| Operator | Routine review and approval of expense receipts and trips; management of ROT/RUT claims; view invoices, collections, and payroll. |
| Principal Administrator | All relevant Operator visibility, plus management of administrative accounts and permissions, sensitive corrections such as invoice restoration or collection correction, and exclusive authority to issue credit notes. |

Neither role may erase audit history. A business correction is recorded as a new audit entry with the actor, reason, and the affected business record's `subject_type` and `subject_id`. The two subject fields are required for a correction and may be absent together for an ordinary entry. A business correction does not reference or replace an earlier audit entry. “View payroll” does not grant authority to approve or execute the AB's employee payroll; that permission remains unspecified. See [Company accounting and employees](company-accounting-and-employees.md).

### Audit trail access

Only the **Principal Administrator** may consult the audit trail. The Operator does not have this permission. Any future entry point for reading audit records must use the private administrative listener and require both individual authentication and per-operation authorization.

The audit query is internal today. A read-only database role limits what its connection can do; it does not identify or authorize the administrator using the application. No HTTP route or CLI exposes the query.

## Integration plan and access constraints

| ID | Status | Planning rule |
|---|---|---|
| INT-01 | Confirmed constraint | No company exists. Development integrations must be accessible with no more than email/password registration; do not assume company onboarding or existing corporate credentials. |
| INT-02 | Confirmed fallback | Use a clearly labeled local banking simulator until an official banking API meets the access constraint. The simulator handles planned flows without moving real money. |
| INT-03 | Simulator scope | Cover incoming OCR payments, partial payments, overpayments, salary transfers, tax payments, refunds, and payment failures. These scenarios test internal flows; they do not certify real-bank readiness. |
| INT-04 | Confirmed control | An incoming payment without valid OCR or a certain invoice match remains pending administrative review and must not generate user salary. |
| INT-05 | Confirmed fallback | Prepare ROT/RUT claim XML for administration to submit manually. No public API or sandbox suitable for this MVP was confirmed. |
| INT-06 | Not selected | No production banking provider is selected. Lunar and Nordea were evaluated, not adopted. Banking access requiring TPP registration, a qualified certificate, company onboarding, or unavailable signing permissions does not satisfy the present development constraint. |
| INT-07 | Not selected | AGI is a separate tax-reporting API path with its own test, credential, and representative-signature constraints. No provider, credentials, or integration has been selected. |
| INT-08 | Desired export | Annual-account filing export is tracked separately as planned iXBRL work; see [Company accounting and employees](company-accounting-and-employees.md). |

### Integration boundaries

- BankID testing is identity testing; it is not access to banking payment APIs.
- The local banking simulator is synthetic and must be clearly distinguished from a live provider. A sandbox flow that auto-approves simulated transfers does not establish production authorization or signing behavior.
- ROT/RUT XML preparation plus manual submission is the accepted fallback. Do not describe it as a confirmed API integration.
- AGI and annual-accounts iXBRL are separate government-service integrations with different access and signature constraints; neither is selected for production access.
- Unknown or ambiguous payment OCR requires administrative review, not inferred matching or salary generation.

Planning references recorded for these boundaries include [Skatteverket: ROT/RUT XML service](https://www.skatteverket.se/foretag/etjansterochblanketter/allaetjanster/schemalagerxml/rotochrutforetag.4.71004e4c133e23bf6db800063583.html), [Nordea Open Banking corporate compliance overview](https://documentation.nordeaopenbanking.com/compliance/corporate/overview), [Lunar sandbox](https://docs.openbanking.lunar.app/sandbox), [Lunar payment API overview](https://docs.openbanking.lunar.app/api-overview/payments), and [Lunar registration and security model](https://docs.openbanking.lunar.app/registration/security_model). These were research references, not adopted providers or tested accounts. See [Sources](sources.md) for the central source register.

## Scope and language notes

The estimated first-year volume is approximately 30 active users and 80 invoices per month, with no firm forecast. It is not a capacity limit or service guarantee. Planned invoice and payslip PDFs are in Swedish; other language behavior is not decided. See [Project overview](project-overview.md) and [Open decisions](open-decisions.md).

## Related decisions

- [Company accounting and employees](company-accounting-and-employees.md) covers AB accounting, employee payroll, and the annual-accounts export boundary.
- [Invoicing and collections](invoicing-and-collections.md) covers end-user invoicing and collection handling.
- [User payroll and reimbursements](user-payroll-and-reimbursements.md) covers collection-funded user earnings, not the AB's employees.
- [Open decisions](open-decisions.md) tracks unresolved implementation and access details.
- [Sources](sources.md) centralizes citations and limitations of source research.
