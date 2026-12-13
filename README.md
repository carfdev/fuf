# fuf

Planned Rust backend for a Swedish **egenanställningsföretag**: a company that invoices customers on behalf of individuals without their own business and pays those individuals through payroll.

**Status: early development, not a working financial platform.** The agreed MVP also includes the future company's accounting and its own employee payroll. No production integrations or real-money operations are configured.

## License

Copyright 2026 carfdev

Licensed under the [Apache License, Version 2.0](LICENSE).

## Find an answer

Start with the **[documentation index](doc/README.md)**. It routes common questions to the relevant rule instead of requiring a transcript search.

| Question | Reference |
| --- | --- |
| What does the company do, and what is in the MVP? | [Project overview](doc/project-overview.md) |
| What belongs in each feature's architecture layers? | [Clean architecture per feature](doc/feature-architecture.md) |
| How are invoices, collections, ROT/RUT and recoveries handled? | [Invoicing and collections](doc/invoicing-and-collections.md) |
| How are commission, user salaries, receipts, mileage and bonuses calculated? | [User payroll and reimbursements](doc/user-payroll-and-reimbursements.md) |
| What about the AB's accounts, annual close and own employees? | [Company accounting and employees](doc/company-accounting-and-employees.md) |
| Who can access the system, and which integrations are simulated? | [Identity, security and integrations](doc/identity-security-and-integrations.md) |
| What has not been decided or legally validated? | [Open decisions](doc/open-decisions.md) |
| What do the Swedish terms mean? | [Glossary](doc/glossary.md) |

## Repository state

The root Cargo package builds a library with audit and invoicing-user features and optional PostgreSQL adapters. There is no backend executable yet. The web framework, API contracts, remaining database schema and migrations, and deployment remain open.

```text
README.md              Project entry point
AGENTS.md              Project-specific instructions for coding agents
doc/                   Versioned Markdown reference library
Cargo.toml             Root Cargo package and test targets
src/lib.rs             Library entry point
src/                   Feature modules and scaffolding
tests/                 Integration tests against the library's public API
bootstrap/             Dependency-injection composition root; no runnable wiring yet
odd/tasks/             Documentation delivery logbook, not product requirements
```

The original `doc/entity-relationship-diagram/example.ts` is an intentionally ignored, local historical sketch. It is not a canonical Rust model, approved database schema or complete specification, and may not exist in another checkout.

## Development boundary

- Rust is the backend language. PostgreSQL is the selected relational database, starting with Docker for local development. No production database deployment has been selected.
- BankID uses its official test environment. Banking uses a **local simulator**, not a selected production bank.
- No company has been formed. Development access must not depend on company onboarding or regulated banking certificates.
- Invoice and payslip PDFs must be in **Swedish**. This does not decide every future UI or document language.
- The estimate of **30 active users and 80 invoices per month** is a planning assumption, not a system limit.

## Local checks

Run `cargo check` to check the library and `cargo test` to run the test suite. There is no server to start with `cargo run`.

The audit repository integration tests are opt-in. Copy [`.env.example`](.env.example) to `.env` and replace the placeholder passwords and port as needed for the dedicated local `fuf_audit_permissions_test` database. `FUF_AUDIT_DATABASE_URL` uses the writer role; `FUF_MIGRATION_DATABASE_URL` uses the migrator role. Apply the audit migration and grant the writer `INSERT` on the payload columns only, not on `id` or `recorded_at`. Do not use a shared or production database.

The current PostgreSQL reader tests use the local migrator to seed and read synthetic records in isolated test transactions. `FUF_AUDIT_READ_DATABASE_URL` is a commented example for a future dedicated test reader; the suite does not require or read it yet.

The tests do not load `.env` automatically. Export its values from your shell before running them:

```sh
set -a
. ./.env
set +a
cargo test --locked --features postgres-integration --test postgres_audit_repository
```

The user repository integration tests use a separate disposable database and the same versioned migrations, not a duplicate schema. See the [PostgreSQL user test setup](tests/user/infrastructure/implementations/fixtures/README.md) for the Docker command and expected role.

The default suite does not require PostgreSQL. Enable `postgres-integration` to compile both PostgreSQL adapters and their integration test targets.

## Before implementation

Read [AGENTS.md](AGENTS.md), then the relevant topic and its open decisions. A confirmed business preference is not a legal opinion, a passed test or permission to operate with real money. In particular, K2 eligibility, payroll rules and refund/recovery treatment require the validations recorded in [open decisions](doc/open-decisions.md).

## Documentation maintenance

Update the topic that owns a rule, then its links and any affected open decision. Preserve meaningful corrections; do not silently reinstate an earlier interpretation from the planning conversation. See [the documentation contract](doc/README.md#how-to-read-and-maintain-these-documents).
