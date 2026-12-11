# Company accounting and employee payroll

[Documentation index](README.md) · Baseline: 2026-12-10

This document records the planned accounting and employee-payroll scope for the platform's own Swedish aktiebolag (AB). It describes planning decisions, not implemented behavior, legal clearance, or approval to use the system for a real company. No company exists yet.

Related: [Project overview](project-overview.md) · [Open decisions](open-decisions.md) · [Sources](sources.md) · [Glossary](glossary.md) · [Invoicing and collections](invoicing-and-collections.md) · [User payroll and reimbursements](user-payroll-and-reimbursements.md) · [Identity, security, and integrations](identity-security-and-integrations.md)

## Company accounting

| ID | Status | Planning rule |
|---|---|---|
| ACC-01 | Confirmed scope; deferred delivery | Complete internal AB accounting remains planned scope, not only invoice/payroll export. The approved delivery priority now uses an external accounting platform in the meantime and defers internal accounting until after the user platform; it is not an initial-release prerequisite. See the [implementation order](feature-implementation-order.md). |
| ACC-02 | Confirmed scope | Include automatically generated entries and administrative manual journal entries for the company's own transactions, including bank fees, purchases, and capital contributions. |
| ACC-03 | Confirmed scope | Include year-end closing and preparation of annual accounts. A responsible human must review and approve both before they are final. |
| ACC-04 | Confirmed | The planned accounting year is the calendar year, 1 January through 31 December. Special first-year dates have not been decided. |
| ACC-05 | Provisional | K2 is the current planning assumption. It is not a final production approval; an accounting adviser must confirm the future company's eligibility before real-company use. |
| ACC-06 | Desired export | Investigate an official structured annual-accounts filing export in iXBRL. An arbitrary JSON export or PDF upload is not a substitute for the requested official format. |
| ACC-07 | Open access detail | Bolagsverket documents a test bench and preparation of test files. Exact API test access without an existing company remains unconfirmed. |

### Annual accounts filing boundary

The planned product scope is generation of an appropriate filing artifact, with human review. Do not describe that as automatic filing or signature. Bolagsverket's documented digital submission flow uses connected software and a company representative's electronic signature or confirmation; the application principal role is not automatically a legal signatory.

The initial research identified these official references; see [Sources](sources.md) for the maintained source register:

- [Bolagsverket: API for digital submission of annual reports and audit reports](https://bolagsverket.se/apierochoppnadata/lamnaforetagsinformation/apifordigitalinlamningavarsredovisningochrevisionsberattelse.5935.html)
- [Bolagsverket: connect to the digital-submission API](https://bolagsverket.se/apierochoppnadata/lamnaforetagsinformation/digitalinlamningavarsredovisningochrevisionsberattelse/apiforanslutningtilldigitalinlamningavarsredovisningochrevisionsberattelse.5936.html)
- [Bolagsverket: submit an annual report digitally](https://bolagsverket.se/sjalvservice/etjanstersjalvservice/lamnainarsredovisningendigitalt/saharlamnarduinarsredovisningendigitalt.1667.html)
- [Bokföringsnämnden: annual-report questions and answers](https://www.bfn.se/fragor-och-svar/arsredovisning/)

## Employees of the AB

Employee payroll is a separate company obligation. It is not the invoice-funded earnings and collection flow for platform users described in [User payroll and reimbursements](user-payroll-and-reimbursements.md).

| ID | Status | Planning rule |
|---|---|---|
| EMP-01 | Confirmed scope | Calculate the AB's own employee payroll in the backend; do not treat payroll as only recording amounts calculated elsewhere. |
| EMP-02 | Confirmed scope | Support both fixed monthly salaries and hourly-paid staff. Administration records hours for hourly-paid staff. |
| EMP-03 | Confirmed | Pay both payroll types monthly on the 25th. If the date is Saturday, Sunday, or a public holiday, schedule payment for the preceding working day. Exact calendar semantics still need definition. |
| EMP-04 | Confirmed | Fixed monthly salary is for the current month; hourly payroll paid on the 25th covers hours worked in the previous calendar month. |
| EMP-05 | Confirmed | Apply vacation, sickness, and other absence adjustments in the following payroll, based on the information available by the payroll cutoff. The exact cutoff has not been defined. |
| EMP-06 | Confirmed control | Administration must review and approve all employee payroll before payment execution, including automatically calculated payroll. |
| EMP-07 | Confirmed control | If required payroll data is missing, keep payroll pending and block approval and payment until administration supplies the information. |
| EMP-08 | Conditional behavior | Calculate absence adjustments only when sufficient input data is available and the relevant labor rule has been explicitly implemented and validated. Do not infer rules from incomplete data. |
| EMP-09 | Open | Whether the AB will join a collective agreement is undecided. The user leans toward doing so, but no agreement is selected. |
| EMP-10 | Open | Pension, insurance, agreement-specific terms, exact salary-tax tables, medical formulas, and other calculation values have not been selected or validated. |
| EMP-11 | Open authorization boundary | The precise staff-payroll approval permission is not defined beyond administration review. Do not assume that routine Operator or Principal Administrator permissions automatically include employee-payroll approval or execution. |

### Payroll controls and non-goals

- Employee payroll must not inherit user-invoice fee, commission, bonus, recovery, or salary rules.
- Do not apply a universal 30% tax assumption to regular employees. Exact tax calculation inputs and rules remain to be decided and validated.
- Payroll calculations must use only labor rules that are expressly implemented and validated. A future collective-agreement decision may affect overtime, holiday, sickness, pension, or insurance terms.
- Manual employee records are in scope as an administrative planning concept; this is not a promise of an employee self-service portal.
- A missing input is a blocking condition, not permission to estimate a payroll amount.

Potential background references recorded during planning include [Verksamt: collective agreements and work environment](https://verksamt.se/personal-rekrytering/kollektivavtal-arbetsmiljo), [Unionen: collective agreements](https://www.unionen.se/rad-och-stod/om-kollektivavtal), and [Unionen: checking a payslip](https://www.unionen.se/rad-och-stod/kolla-din-lonespecifikation). They do not select an agreement or establish the future company's legal obligations.

## Planning assumptions and capacity

The initial estimate is approximately 30 active users and 80 invoices per month during the first year. These are uncertain planning assumptions, not limits, targets, or capacity guarantees. See [Project overview](project-overview.md).

The planned invoice and payslip PDFs are Swedish-language artifacts. This does not decide the language of other documents, UI, or interfaces. See [Open decisions](open-decisions.md).

## Related decisions

- [Invoicing and collections](invoicing-and-collections.md) covers platform-user invoice handling and invoice-funded user earnings.
- [User payroll and reimbursements](user-payroll-and-reimbursements.md) covers those user earnings, recoveries, and reimbursements; it is not the AB's employee payroll.
- [Identity, security, and integrations](identity-security-and-integrations.md) describes the planned payment simulator, administrative roles, and integration constraints.
- [Sources](sources.md) is the central record of references and their evidentiary limits.
