# Spatial Core Conformance Plan (M11)

## Purpose

Define the compatibility gate for migrating the remaining Numou Geo primitives into Idrisi. This document deliberately does not invent behavior for the legacy grid or encoded-polyline APIs. The original Java implementation and its tests are the normative source until equivalent Rust behavior is proven.

## Confirmed legacy surface

The Numou Geo repository README identifies these public capabilities:

- `GeoGrid`: configurable angular grid bucketing.
- `GeoGridCell`: cell representation.
- `GeoPolylineCodec`: provider-neutral encoded-polyline codec at precision 5.

The README does not specify constructor signatures, cell-key formatting, bucket boundary rules, longitude normalization, pole behavior, malformed-polyline handling, integer overflow behavior, or exact rounding. These details must be extracted from source and tests before porting.

## M11 exit criteria

### 1. Source and consumer audit

- [ ] Capture the complete Java source for `GeoGrid`, `GeoGridCell`, and `GeoPolylineCodec`.
- [ ] Capture all direct and indirect unit tests, fixtures, and public call sites.
- [ ] Record package names, public constructors/methods, visibility, and documented defaults.
- [ ] Identify consumers that persist or exchange grid-cell keys or encoded polylines.
- [ ] Record any compatibility facade in Numou Mobility that delegates to these primitives.

### 2. Grid conformance

Before implementation, document and test:

- Angular cell-size units and supported ranges.
- Latitude/longitude-to-row/column mapping and origin convention.
- Boundary ownership for coordinates exactly on cell edges.
- Behavior at latitude ±90° and longitude ±180°.
- Whether longitude is normalized or rejected outside the WGS84 range.
- Stable cell-key format and round-trip parsing behavior.
- Neighbor/candidate enumeration behavior, if exposed.
- Whether returned cells are candidate buckets only; they must not be described as exact spatial predicates.

Rust tests must include every legacy golden vector, plus explicit edge cases for poles, antimeridian, negative coordinates, and cell boundaries.

### 3. Encoded-polyline conformance

The legacy README identifies precision 5 but does not fully define codec behavior. Before porting, record:

- Coordinate input order and output order.
- Precision scaling and exact rounding rule (including negative half-way values).
- Delta encoding, signed-value transform, and variable-length chunk encoding.
- Empty input and single-point behavior.
- Malformed/truncated input behavior.
- Integer-width and overflow handling.
- Whether decode rejects invalid characters or reports a structured error.

Rust tests must compare byte-for-byte encoded strings and decoded coordinates against legacy Java golden vectors. Round-trip tests alone are insufficient because two mutually compatible but non-identical encoders can still disagree with persisted data.

### 4. Shared language-neutral fixtures

Add fixtures under `contracts/conformance/spatial-core/` after the source audit. Each fixture must identify:

- Contract/version.
- Input values and coordinate order.
- Expected output or expected error.
- Units and precision.
- Provenance (legacy Java test/class and test name).
- Whether the case is a normative compatibility vector or an additional Idrisi safety case.

Rust tests should consume these fixtures. Future Java/TypeScript/Flutter SDKs can reuse the same vectors.

### 5. Rust API requirements

- Keep the spatial core independent of HTTP, SQLx/PostGIS, Tokio, map vendors, and Numou business policy.
- Keep units explicit in names and documentation.
- Return typed errors for invalid inputs; do not silently clamp or normalize unless legacy behavior explicitly requires it.
- Document candidate-index operations separately from exact geometric predicates.
- Do not log raw user coordinates in error paths or tests.
- Preserve the existing `GeoPoint`, `GeoDistance`, `GeoBounds`, and `GeoRadius` semantics unless a separately reviewed breaking change is approved.

## Implementation sequencing

1. Complete source and consumer audit.
2. Add legacy-derived golden fixtures.
3. Implement `GeoGrid` and `GeoGridCell` against those fixtures.
4. Implement the precision-5 polyline codec against byte-for-byte fixtures.
5. Add property and adversarial tests.
6. Run formatting, tests, Clippy, and cross-language fixture checks.
7. Only then mark the legacy primitives as migrated.

## Verification commands

```sh
cargo fmt --all -- --check
cargo test -p idrisi-spatial-core
cargo clippy -p idrisi-spatial-core --all-targets -- -D warnings
```

Do not mark M11 complete until these checks pass in CI and the legacy golden vectors are reviewed.
