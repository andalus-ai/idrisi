# ADR-0002: Consolidate Numou Geo into Idrisi

- **Status:** Proposed
- **Date:** 2026-12-28
- **Supersedes:** the separate-repository interoperability direction recorded in ADR-0001
- **Decision owners:** Idrisi maintainers and Numou capability maintainers

## Context

The Andalus ecosystem currently maintains two geospatial repositories:

- `numou-geo`: a small Java/Maven capability containing provider-neutral geographic primitives and deterministic semantics.
- `idrisi`: a Rust-first, independently deployable geospatial platform with APIs, PostGIS catalog/storage, ingestion and publication workflows, map/tile infrastructure, and planned routing, geocoding, raster, and offline capabilities.

Maintaining two canonical geospatial foundations creates avoidable duplication in ownership, contracts, documentation, testing, and release governance. The product direction is for Idrisi to be the single source of truth for geospatial capabilities.

## Decision

Consolidate geospatial domain semantics, service contracts, implementations, tests, documentation, and release governance under the Idrisi repository.

Retire `andalus-ai/numou-geo` as a separately developed repository only after the migration and consumer transition are complete.

Idrisi remains a standalone product. It MUST NOT depend on Numou business modules, Numou's Java artifacts, or Numou-specific policies. Numou and other Andalus products consume Idrisi through stable, versioned APIs and generated or maintained client SDKs.

The Rust implementation in Idrisi is canonical. Java, Flutter, TypeScript, and other SDKs are clients of Idrisi contracts; they are not parallel owners of geospatial business logic.

## Target ownership

| Capability | Canonical owner |
|---|---|
| Coordinate/CRS contracts, validation, units and axis-order semantics | Idrisi spatial foundation |
| Points, bounds, distance models, radius predicates, geometry operations | Idrisi spatial foundation |
| Spatial indexing, query execution and PostGIS integration | Idrisi |
| Geocoding and address search | Idrisi |
| Routing, route matrices and ETA | Idrisi |
| Map APIs, styles, vector/raster tiles and rendering integrations | Idrisi |
| Dataset catalog, provenance, ingestion, publication and offline packages | Idrisi |
| Cross-language conformance fixtures and public API schemas | Idrisi |
| Java/Flutter/TypeScript SDKs | Idrisi |
| Tenant authorization, consent, retention and business eligibility | Consuming application / trusted platform boundary |
| Dispatch, delivery, property, venue and other business workflows | Consuming application |

## Migration principles

1. Inventory all Numou Geo source, tests, fixtures, build metadata, documentation, release artifacts, and known consumers before moving code.
2. Port behavior into Idrisi's Rust domain model; do not mechanically copy Java classes into Rust or introduce a permanent Java runtime dependency.
3. Preserve documented semantics where they are correct and useful: WGS84 validation, explicit coordinate order, metre units, spherical distance model, inclusive/antimeridian-aware bounds, radius boundary behavior, angular grid semantics, and precision-5 polyline quantization.
4. Explicitly document intentional differences between old Java behavior and new Idrisi behavior. Never claim numerical equivalence without conformance evidence and tolerances.
5. Add language-neutral golden fixtures and test the Rust implementation before publishing corresponding SDK methods.
6. Keep consumer compatibility facades temporarily where needed. Migrate consumers to Idrisi SDKs/API contracts incrementally, with deprecation windows and compatibility tests.
7. Idrisi APIs must be usable by non-Numou customers and must not encode Numou tenant, identity, billing, or business policy.
8. Avoid committing geographic datasets, generated tiles, routing graphs, or raster assets to Git.

## Required migration gates

- **G0 — Inventory:** complete package/source/test/docs/consumer/dependency inventory; record exact artifacts and published versions.
- **G1 — Contract:** approve Idrisi-owned spatial semantics and language-neutral conformance fixtures.
- **G2 — Port:** implement and test the Rust spatial foundation in Idrisi; no consumer migration until parity and deliberate differences are documented.
- **G3 — SDK:** publish versioned Idrisi API schemas and Java SDK first for JVM consumers; add other SDKs based on actual consumers.
- **G4 — Consumer migration:** update each consumer, verify builds and behavior, and remove direct Numou Geo artifact dependencies.
- **G5 — Retirement:** archive Numou Geo with a migration notice, preserve repository history and release references, and update links/docs. Do not delete repository history.

## Rollback and compatibility

Keep the Numou Geo repository available and read-only during the migration. If a consumer cannot migrate safely, retain its existing dependency temporarily with an explicit owner and removal issue. Do not delete packages, tags, or historical releases as part of the first migration.

## Consequences

**Positive**
- One canonical owner for geospatial semantics, contracts, tests, and roadmap.
- Idrisi can serve Numou, Alhambra, external applications, and third parties.
- Avoids Java/Rust runtime coupling and duplicate implementation governance.

**Trade-offs**
- Idrisi gains responsibility for small, dependency-light primitives as well as platform services.
- SDK compatibility and release governance become important platform obligations.
- Repository retirement requires coordinated consumer and package migration.

## Immediate next steps

1. Complete the Numou Geo inventory and identify every consuming repository and published artifact.
2. Add the Rust spatial foundation to Idrisi as a dependency-light crate.
3. Port behavior behind shared golden fixtures.
4. Establish the Java SDK/API contract only after the canonical Idrisi API shape is approved.
