# ADR-0001: Interoperate with Numou Geo through language-neutral contracts

- **Status:** Proposed
- **Date:** 2026-12-28
- **Decision owners:** Idrisi maintainers

## Context

The Andalus ecosystem contains two complementary geospatial projects:

- Numou Geo is a provider-neutral Java capability for reusable geographic primitives and deterministic semantics.
- Idrisi is a self-hosted, Indonesia-first Rust geospatial platform for spatial APIs, datasets, ingestion, maps/tiles, routing, geocoding, raster/terrain, and offline regional distribution.

Both need consistent coordinate, unit, boundary, and precision semantics. A direct runtime dependency would couple independently deployable systems and undermine Idrisi's Rust-first design.

## Decision

Keep the projects independently buildable and deployable. Integrate through language-neutral, versioned contracts and shared conformance fixtures, not through Java/Rust runtime dependencies.

Idrisi owns service APIs, spatial persistence/query execution, dataset lifecycle, geocoding, routing, map rendering, and offline packages. Numou Geo owns reusable geographic primitives and its documented geometry semantics. Business capabilities own tenant context, authorization, consent, retention, and business policy.

## Contract requirements

- Default interchange CRS is WGS84 / EPSG:4326.
- GeoJSON coordinate order is longitude then latitude.
- Distance and radius fields use metres and explicitly identify their distance model.
- Idrisi must not claim numerical equivalence with Numou Geo's spherical great-circle approximation unless verified by shared fixtures and a stated tolerance.
- Bounds are inclusive and support antimeridian crossing.
- Coordinate order, finite/range validation, precision, and CRS transformation are explicit at every boundary.
- Candidate retrieval must be distinguished from exact results; exact radius queries require a complete candidate set followed by the declared exact predicate.
- Straight-line distance, road-network distance, and travel time are separate concepts.
- Sensitive coordinates are excluded from default logs, traces, metric labels, and exception messages.
- Tenant/resource authorization is enforced by the owning service and cannot rely on caller-supplied tenant identifiers alone.

## Consequences

**Positive**
- Idrisi remains Rust-first and independently deployable.
- Numou Geo remains reusable without Idrisi or a map vendor.
- Other Numou capabilities can consume Geo primitives without adopting Idrisi.
- Conformance fixtures make cross-language behavior testable.

**Trade-offs**
- Contract and fixture changes require coordinated compatibility review.
- Some distance calculations may intentionally differ by model; APIs must identify those differences.
- Idrisi must implement its own Rust types and adapters rather than reusing Java classes.

## Implementation plan

1. Align this ADR with Numou Geo's M9 interoperability contract.
2. Add language-neutral conformance fixtures in both repositories.
3. Publish versioned Idrisi spatial API schemas with explicit semantics.
4. Validate one real consumer integration before adding broader adapters.

## References

- Numou Geo: docs/IDRISI-INTEROPERABILITY-M9.md
- Idrisi architecture: docs/architecture/overview.md
- Numou Geo spatial query contract: docs/SPATIAL-QUERY-CONTRACT-M7.md
