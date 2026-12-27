# Numou Geo consolidation inventory

**Snapshot date:** 2026-12-28  
**Status:** Initial repository-level inventory; source-level audit still required.

## Repository facts verified

- Repository: `andalus-ai/numou-geo`
- Build: Maven multi-module parent project.
- Root artifact: `tech.kayys.numou:numou-geo`
- Current declared module: `geo-domain`
- Parent: `tech.kayys.numou:numou-parent:0.1.0-SNAPSHOT`
- BOM: `tech.kayys.numou:numou-bom`
- Package publication: GitHub Packages Maven repository at `andalus-ai/numou-geo`
- Root README describes the artifact as provider-neutral domain semantics, not a service.

## Capability inventory from the repository README

| Capability | Existing behavior / caveat | Idrisi destination |
|---|---|---|
| `GeoPoint` | Validated WGS84 decimal-degree point | Rust spatial foundation |
| `GeoDistance` | Great-circle distance and path-length estimates in metres; spherical approximation | Rust spatial foundation; name distance model explicitly |
| `GeoBounds` | Inclusive bounds; supports antimeridian crossing | Rust spatial foundation |
| `GeoRadius` | Exact spherical-radius predicate; inclusive boundary | Rust spatial foundation |
| `GeoGrid`, `GeoGridCell` | Configurable angular bucketing; coarse candidate buckets, not equal-area or distance guarantees | Rust spatial foundation |
| `GeoPolylineCodec` | Provider-neutral precision-5 encoded-polyline codec; quantized, not lossless | Rust spatial foundation / API codec |
| Rounded coordinate display | Reduces accidental precision leakage in logs | Rust display/redaction policy; never use as persistence format |

## Explicitly absent from current Numou Geo scope

The README explicitly says the current domain artifact does not provide:
- stored-location query API;
- road routing or travel-time estimates;
- geocoding or address validation;
- topology-aware polygon operations;
- administrative-boundary datasets;
- PostGIS adapter.

These are Idrisi platform capabilities or future roadmap items, not code to migrate from Numou Geo.

## Consumer compatibility notes recorded by Numou Geo

- Mobility `LatLng` and `Polyline` are compatibility facades over shared primitives.
- Mobility `GeoMath` delegates great-circle distance and path-length accumulation to Geo.
- Mobility `GeoCell.of` delegates angular cell calculation while preserving existing index and database key format.
- Mobility's fixed 0.01-degree cell size, legacy key format, candidate-cell enumeration, dispatch behavior, GPS plausibility/movement policy, route-estimation fallback, and service coverage rules remain Mobility-owned.
- Inventory's `BigDecimal` coordinate model was explicitly not migrated by the capability change.

## Source-level audit still required

The README is not a substitute for inspecting the full repository. Before porting, enumerate:
- all Java source files and public types in `geo-domain`;
- unit/property tests and test fixtures;
- Maven plugin/dependency versions and Java baseline;
- published package versions and downstream dependency declarations;
- GitHub workflows and package publishing configuration;
- docs beyond README, including M7 spatial query contract;
- all Andalus repositories importing `tech.kayys.numou` Geo artifacts.

For each public method, record signature, validation behavior, units, coordinate ordering, numerical model, error behavior, and compatibility consumers.

## Migration disposition

No source files or published packages are deleted by this inventory. Numou Geo remains available during migration. Retirement is gated on G0–G5 in Idrisi ADR-0002.
