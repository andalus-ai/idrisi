# ADR-0001: Make Idrisi the canonical geospatial platform

- **Status:** Proposed
- **Date:** 2026-12-28
- **Decision owners:** Idrisi and Numou maintainers

## Context

The Andalus ecosystem has two geospatial repositories:

- **Idrisi** is a self-hosted, Indonesia-first geospatial platform. It already owns the Rust platform services, spatial persistence and query execution, dataset catalog and lifecycle, ingestion, map/tile delivery, and planned routing, geocoding, raster/terrain, and offline distribution.
- **Numou Geo** is a Java capability containing reusable geographic primitives and deterministic semantics.

Maintaining two independently evolving geospatial sources of truth creates duplicated ownership, contracts, tests, documentation, release coordination, and the risk that consumers choose inconsistent implementations. The ecosystem needs one canonical owner for geospatial semantics and services.

## Decision

Consolidate geospatial ownership in **Idrisi**. Idrisi becomes the single source of truth for geospatial capabilities, contracts, implementations, conformance fixtures, documentation, and release compatibility.

Numou Geo is to be retired as a standalone repository after its reusable functionality and consumer dependencies have been audited and migrated. Do not add new features to Numou Geo or introduce new dependencies on it during the transition, except narrowly scoped fixes required to keep existing consumers working until migration.

Idrisi remains a standalone, Rust-first platform. It must not absorb Numou business workflows or business-specific policies. Numou products consume Idrisi through stable, versioned APIs and supported SDKs/adapters. Idrisi does not depend on Numou runtime modules.

## Ownership boundaries

Idrisi owns:
- Canonical coordinate reference, axis-order, units, precision, geometry, distance-model, bounds, and spatial-query semantics.
- Geospatial API schemas, compatibility policy, error vocabulary, and language-neutral conformance fixtures.
- Spatial persistence, indexing, candidate retrieval, exact spatial predicates, and provider adapters.
- Dataset/source catalog, provenance, licensing, ingestion, validation, versioning, publication, and rollback.
- Geocoding, routing, map/tile services, raster/terrain, offline packages, and geospatial SDK contracts.

Numou business capabilities continue to own:
- Tenant identity propagation and business authorization decisions.
- Consent, purpose limitation, retention, deletion requests, and business audit policy.
- Domain workflows such as ride dispatch, courier fulfillment, rent/property workflows, project sites, and service coverage.
- Business-specific location models and policies that are not universal geospatial semantics.

Iket remains the independently maintained public API gateway. Idrisi must not create a second gateway.

## Canonical interoperability rules

- Default interchange CRS is WGS 84 / EPSG:4326.
- GeoJSON coordinate order is longitude, latitude.
- APIs explicitly identify coordinate order, CRS, units, precision, and transformation behavior.
- Distance values use metres and identify the calculation model. Spherical estimates, ellipsoidal geodesic calculations, road-network distance, and travel time are distinct.
- Bounds are inclusive and support antimeridian crossing.
- Candidate retrieval is not an exact result. Exact radius queries require a complete candidate set followed by the declared exact predicate.
- Source CRS metadata is preserved; coordinates are transformed rather than relabeled.
- Vertical values identify units and vertical datum where applicable.
- Sensitive coordinates are excluded from default logs, traces, metric labels, and exception messages.
- Caller-supplied tenant identifiers are not proof of authorization. Consumers enforce resource authorization and privacy policy at their own boundary; Idrisi applies configured resource/tenant isolation to hosted data.

## Migration plan

1. **Freeze duplicate growth:** stop adding capabilities to Numou Geo; record any emergency compatibility-only fixes.
2. **Inventory consumers:** identify every Numou Geo artifact, public type, method, transitive dependency, package publication, CI workflow, and consumer in the Numou Core catalog and split repositories.
3. **Classify functionality:** map each primitive and behavior to an Idrisi-owned contract or implementation. Preserve behavior only when it is correct and generally useful; do not blindly port Java structure into Rust.
4. **Port and verify:** implement canonical Rust semantics and shared fixtures in Idrisi. Include boundary/property tests for invalid coordinates, antimeridian, poles, precision, distance models, geometry validity, and candidate completeness.
5. **Publish consumer interfaces:** stabilize versioned HTTP contracts first, then provide generated or maintained Java, Flutter/Dart, and TypeScript SDKs where real consumers require them. SDKs are clients of Idrisi, not alternate semantic authorities.
6. **Migrate consumers:** move Numou modules to Idrisi APIs/SDKs behind explicit adapters. Preserve temporary compatibility facades only inside consumers and give them a removal date.
7. **Retire Numou Geo:** after repository-wide references are removed, builds and CI pass, package consumers are migrated, and release/dependency checks are clean, archive or delete the standalone repository with a migration notice and canonical Idrisi links.

The Numou Geo repository must not be deleted until steps 2–6 are evidenced. The repository owner may delete it after the retirement checklist is complete.

## Consequences

**Positive**
- One canonical geospatial implementation and contract authority.
- Less semantic drift and duplicated maintenance across Java and Rust.
- Idrisi can evolve as a coherent, independently deployable platform.
- Numou capabilities use one supported integration surface.

**Trade-offs**
- Existing Numou Geo consumers require migration and may need temporary adapters.
- Idrisi must provide well-versioned APIs and suitable SDKs before consumers can migrate safely.
- Centralizing geospatial services increases the importance of Idrisi availability, compatibility, and operational maturity.

## Guardrails

- Do not move Numou business rules, tenancy policy, or domain workflows into Idrisi.
- Do not make every Numou service synchronously dependent on Idrisi for operations that can safely use cached or locally retained data.
- Define timeout, retry, cache, offline, and degraded-mode behavior per consumer use case.
- Do not claim a capability is production-ready until its implementation, tests, operational runbook, and data licensing are verified.
- Avoid creating crates or services solely to match a proposed module list; split only when ownership and deployment needs justify it.

## References

- Idrisi architecture: ../architecture/overview.md
- Idrisi implementation plan: ../roadmap/implementation-plan.md
- Numou Geo repository (migration source): https://github.com/andalus-ai/numou-geo
- Numou module catalog: https://github.com/andalus-ai/numu
