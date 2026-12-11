# Project agent instructions

## Read before working

Read [README.md](README.md), the [documentation index](doc/README.md), the owning topic for the requested change, and the relevant [open decisions](doc/open-decisions.md). Use confirmed planning decisions, not earlier interpretations from chat or the historical TypeScript sketch.

This file adds project context; it does not replace higher-priority instructions or the user's scope for the current task. A documentation baseline is not permission to implement features, use credentials, operate remotely, publish, or move real money.

## Repository status

- The backend language is Rust. The root Cargo package builds a library and runs tests; there is no backend executable or selected framework. PostgreSQL is selected for persistence, starting with Docker for local development. The optional audit adapter has local integration tests; no production database deployment is configured. See [local checks](README.md#local-checks).
- `src/` holds feature modules and scaffolding. Inspect the source before claiming any feature behavior is implemented. Do not invent crate responsibilities, endpoints or schemas.
- The local, ignored `doc/entity-relationship-diagram/example.ts` is a historical sketch, not the canonical schema. It may be absent from another checkout.
- Keep new reference Markdown versionable. Preserve the ignored historical diagram and local `.atl/` / `.codegraph/` metadata unless explicitly authorized otherwise.

## Scope and evidence

- Treat **Confirmed** as product intent, **Provisional** as an assumption awaiting validation, and **Open** as unresolved. None means implemented, tested or legally approved.
- Do not silently decide open financial, employment, accounting or identity rules. Ask one focused question when a genuine owner decision blocks the requested work.
- Record an accepted change in its owning document and affected open-decision entry; update dependent examples and links. Keep the index navigable instead of copying every rule into this file.
- Recheck current official sources before implementing time-sensitive tax, labor or provider rules. Preserve source date and applicability; do not treat a vendor sandbox as production-access approval.

## Financial invariants

- Keep collection-funded invoicing-user payroll separate from the AB's own employee payroll. The [user-payroll](doc/user-payroll-and-reimbursements.md) commission/bonus rules do not automatically apply to employees.
- Use actual identified, allocated collections, not invoice face value, to fund user salary. Uncertain OCR/matching must stay under administrative review without generating salary. Excess payments are not salary or commission income.
- Apply approved recovery before the new commission base and its tier selection. Do not reframe it as an edit to a past salary or silently declare its legal treatment settled. Follow [invoicing and recovery](doc/invoicing-and-collections.md).
- Do not hard-code universal `31.42%`, `30%`, `1.3142` or `0.7` payroll rules. Contribution selection uses applicable rules; withholding adjustments and regular-payroll cases need their documented treatment.
- Preserve the distinction between issued invoice, internal ROT/RUT claim record, credit note, collection, salary calculation and payment. Soft deletion is not fiscal cancellation; only Principal Administrator may issue credit notes.
- Do not implement from an illustrative monetary example as if it selected precision, rounding, input-VAT eligibility or a complete tax-allocation policy. Resolve the relevant open item first.
- Staff payroll approval/payment must be blocked by missing required data or unsupported/unvalidated labor rules. Staff payroll requires administrative review before payment.

## Identity, access and integrations

- Preserve the private administrative entry point. Do not expose administrative routes through the public listener, proxy or domain, and do not treat a different port or absent DNS record as isolation.
- VPN access does not replace individual administrator authentication, MFA or per-operation permissions. Operator and Principal Administrator are distinct; neither may erase audit history. Consult the [permission boundaries](doc/identity-security-and-integrations.md).
- Confirm payout-account changes with fresh BankID authentication, without adding an administrative approval gate. Do not reroute transfers already sent or in process.
- Use the official BankID **test** environment and a clearly labeled local banking simulator for the current development scope. Do not connect real banking, introduce production credentials or submit real filings merely because documentation describes a future flow.
- No production bank is selected. Do not silently adopt Lunar, Nordea, TPP registration or qualified banking certificates. No company exists yet; provider onboarding must respect the recorded development-access constraint.
- ROT/RUT XML generation plus manual administrative submission is the accepted path. iXBRL generation, AGI validation and completed official filing are different operations with separate access/signature conditions.

## Artifact language and implementation checks

- Use English for code, identifiers, comments and technical documentation unless the user requests otherwise or an established artifact language applies. Invoice and payslip PDFs must be **Swedish**; do not infer other UI/report languages.
- Keep requested implementation proportional and reuse existing helpers once they exist. Add behavioral regression checks for the rule being changed; do not invent a runner or claim a check passed without running it.
- For documentation-only work, read back the result, check local links/anchors, detect contradictions and verify that Git includes the intended files. Assess operational guidance separately from passive reference prose under the applicable review policy.
- Report failed, skipped or unavailable checks honestly. Generated documentation and simulated payment success are not evidence of production readiness.

## Topic map

- [Product and scope](doc/project-overview.md)
- [Invoices, collections, ROT/RUT, credit notes and recovery](doc/invoicing-and-collections.md)
- [User payroll, commission, expenses, trips and bonus](doc/user-payroll-and-reimbursements.md)
- [AB accounting, annual accounts and staff payroll](doc/company-accounting-and-employees.md)
- [Identity, administrative security and integration constraints](doc/identity-security-and-integrations.md)
- [Open decisions](doc/open-decisions.md), [sources](doc/sources.md), [glossary](doc/glossary.md)
