# Clean architecture per feature

**Confirmed: organize each feature using clean architecture, keeping business rules independent of delivery mechanisms and technical providers.** Apply the same initial directory structure to `shared`.

Decision date: 2026-12-10. This documents the intended design, not an implemented or automatically enforced dependency graph.

[Documentation index](README.md) · [Implementation order](feature-implementation-order.md) · [Open decisions](open-decisions.md)

## Initial structure

```text
src/<feature>/
  domain/
  application/
    repositories/
    use_cases/
  infrastructure/
    mappers/
    implementations/
  presentation/

bootstrap/
```

All 22 features and `shared` start with these four directories for consistency. A layer that a feature does not need may be removed later; empty directories do not justify inventing code or abstractions. Empty directories are local scaffolding and are not tracked by Git.

Apply the internal subdirectories uniformly too: `application/repositories` contains repository abstractions, `application/use_cases` contains use cases, `infrastructure/mappers` contains entity/persistence conversions, and `infrastructure/implementations` contains concrete repository implementations.

`presentation` must also be subdivided, but its internal directories are feature-specific: organize them around the external packages, integrations or delivery boundaries that the feature actually uses. Do not copy one fixed presentation subdirectory template into every feature or select packages in advance. Create the relevant directories when those needs are known; the currently empty presentation directories do not represent a finalized internal layout.

Keep `domain` flat initially: one `<name>_entry.rs` file is the starting point for a feature that needs an entity. Do not pre-create entity/value-object/service subdirectories or extra domain types. Revisit this simple starting point when actual business rules require more structure, rather than treating one entity file as a permanent limit or inventing an entity for `shared`.

`bootstrap/` is at the repository root, outside `src/` and the features. It is the composition root, not a fifth feature layer.

The initial root Cargo package uses `src/lib.rs` to expose implemented features under `src/`. Feature folders are modules, not separate Cargo packages today. This does not select the final workspace or executable layout.

## Responsibilities of each layer

| Layer | Purpose and contents | Keep out |
| --- | --- | --- |
| `domain` | Start with one entity file and its business behavior. If later needed, this layer also owns value objects, invariants, business policies and domain errors; these are possible responsibilities, not mandatory initial files. Keep the business model independent of repository contracts required by application use cases. | Repository abstractions, third-party dependencies, HTTP types, database models, provider SDKs, file-system access and imports from other layers. |
| `application` | Own repository abstractions in `repositories/` and use cases in `use_cases/`, including their input/output types. Repository traits express the operations the use cases need using inner-layer types, independent of persistence. Use cases coordinate domain behavior through these abstractions, never concrete repositories. | Third-party dependencies, concrete database queries, HTTP formatting and provider SDKs. |
| `infrastructure` | Implement application repository abstractions in `implementations/`. Put bidirectional persistence mappers in `mappers/` to convert storage representations to and from domain entities. Keep database drivers, queries and storage-specific details here. | Ownership of business policies or use-case decisions; repository/ORM types leaking into domain entities or use-case contracts. |
| `presentation` | Isolate the external-facing, changeable boundary: API handlers/controllers, transport DTOs, protocol parsing/formatting and external-service adapters such as BankID or the local banking simulator. These adapters implement inner contracts where needed. In this backend, presentation is not necessarily a graphical UI. | Business calculations, direct database queries and bypassing use cases to perform business operations through repositories. |

For example, `presentation` parses an invoice request, a use case in `application/use_cases` coordinates invoice creation through a contract in `application/repositories`, `domain` enforces invoice rules, and the injected repository in `infrastructure/implementations` uses `infrastructure/mappers` to map and persist the entity. Transport mappings belong in `presentation`. This illustrates responsibilities without selecting an endpoint, database, schema or exact issuance lifecycle.

## Dependency direction

Source dependencies point inward:

```text
presentation   -> application -> domain
infrastructure -> application repository abstractions -> domain types
bootstrap      -> concrete adapters, use cases and entry points
```

| Importing layer | Allowed project-layer imports, within the feature or across feature boundaries |
| --- | --- |
| `domain` | `domain` only. |
| `application` | `domain` and `application` only. |
| `infrastructure` | `domain`, `application` and `infrastructure`; never `presentation` or `bootstrap`. |
| `presentation` | `domain`, `application`, `infrastructure` and `presentation`; never `bootstrap`. |
| Root `bootstrap/` | The layers needed to assemble the application. No feature imports the composition root. |

These are layer ceilings, not permission to bypass use cases or consume private modules. Cross-feature imports must use intentionally exposed contracts, stay acyclic and respect the implementation order. In particular, domain may import another implemented feature's domain, and application may import another implemented feature's domain or application, but neither may import an outer layer indirectly through a re-export.

Neither `domain` nor `application` may depend on third-party crates, frameworks, SDKs or technical implementation crates. Rust language and standard-library facilities are not third-party dependencies. Project-owned imports must obey the table, including imports from `shared`: shared infrastructure is not a shortcut into a pure layer. Keep external-library types and framework annotations out of inner contracts as well.

Repository abstractions belong in `application/repositories`; use cases belong in `application/use_cases`. Concrete repositories belong in `infrastructure/implementations`, and entity/persistence mappers belong in `infrastructure/mappers`. Other inner integration contracts must likewise avoid concrete providers. `presentation` invokes use cases for business operations; concrete adapter assembly belongs in `bootstrap/`, not in handlers or use cases.

The latest owner decision places repository abstractions in `application`, superseding the earlier domain-owned repository convention. The root `bootstrap/` composition location remains confirmed.

The runtime call flow may reach an infrastructure adapter through an interface. That does not reverse the source dependency: the adapter implements the inner contract, rather than the inner layer importing the adapter.

Directory names alone do not enforce these rules. Module boundaries, imports and tests must preserve them when implementation begins. This decision does not require a separate Cargo crate for every layer or select the final manifests and exports.

## Feature boundaries and shared code

Organize behavior by feature first, then by layer. One feature must not reach into another feature's private repository implementations or transport internals. Define the necessary public boundary explicitly when implementing an interaction; exact cross-feature contracts and wiring remain open within the import rules above.

`shared` follows the same layer responsibilities, but is not a business feature or an implementation-order step. Add only genuinely common elements needed by implemented features. It must not depend back on feature-specific modules or become a collection of unrelated business rules.

Keep collection-funded user payroll separate from employee payroll. A similar calculation or directory name does not justify merging their business policies.

## Dependency injection composition

Use the root `bootstrap/` directory to construct concrete repositories and external adapters, inject them into use cases through inner abstractions, and connect use cases to presentation entry points. Use explicit construction and parameter passing rather than a global service locator.

Keep assembly split into small, feature-named files, such as `invoices_composition.rs` and `user_payroll_composition.rs`, with a thin top-level assembly point. These are naming examples, not implemented files. Add wiring only for implemented features; the composition root contains no business logic and does not become a single large file.

This location does not select a dependency-injection library, framework, executable manifest or Cargo module layout. Preserve the private administrative entry point when wiring eventual application listeners; composition is not permission to merge public and administrative exposure.

## File responsibilities and object-oriented design

- Prefer many small, focused files over excessively long files. Give each Rust implementation file one well-defined responsibility and a descriptive `snake_case` name that explicitly includes its role, even when its parent directory already identifies that role. Module entry files such as `mod.rs`, `lib.rs` and `main.rs` retain their conventional names when needed and contain only the appropriate module/entry-point wiring.
- Separate entities, repository abstractions, use cases, repository implementations, mappers and handlers instead of placing unrelated responsibilities in a generic utility file. No arbitrary line-count limit is selected.
- Use object-oriented design wherever appropriate as the default approach: Rust structs with methods and encapsulated state, traits for abstractions, and composition for assembling behavior. Use cases and adapters receive their collaborators explicitly; avoid relying on mutable global state.
- Prefer composition and trait-based polymorphism rather than attempting to reproduce class-inheritance hierarchies. Keep related methods together; small files do not mean splitting every method into an unrelated object or introducing empty abstractions.

| Responsibility | Example filename | Location |
| --- | --- | --- |
| Entity | `invoice_entry.rs` | `domain/` |
| Value object | `money_value_object.rs` | `domain/` |
| Repository abstraction | `invoice_repository.rs` | `application/repositories/` |
| Use case | `create_invoice_use_case.rs` | `application/use_cases/` |
| Repository implementation | `invoice_repository_impl.rs` | `infrastructure/implementations/` |
| Persistence mapper | `invoice_mapper.rs` | `infrastructure/mappers/` |
| Handler | `create_invoice_handler.rs` | A feature-specific subdirectory under `presentation/` |
| Dependency composition | `invoices_composition.rs` | Root `bootstrap/` |

These are naming examples, not implemented files, required initial types or approved schemas/APIs. In particular, the value-object example does not require adding a file beyond the initial entity. Follow the same explicit-role naming rule for other responsibilities, such as DTOs, errors and adapters. Do not use a generic filename like `invoice.rs` when the file's actual role is entity, mapper or repository.

## Persistence

PostgreSQL is the selected relational database, starting with Docker for local development. The backend is asynchronous, with Tokio as the runtime and SQLx as the database toolkit. Keep SQLx, SQL and storage mapping in infrastructure, behind the application repository contracts. Application contracts for database I/O are asynchronous but do not depend on Tokio or SQLx. The schema, migration approach, transaction boundaries and production deployment remain open.

## Scope and pending choices

Follow the approved [feature implementation order](feature-implementation-order.md): earlier features must not require unavailable later features. Add those integrations when the later features are implemented.

The framework, API, transaction design, providers and unresolved financial policies remain open. Resolve the relevant [open decisions](open-decisions.md#integrations-and-engineering) before implementing the affected behavior. No production operation is authorized by this document.
