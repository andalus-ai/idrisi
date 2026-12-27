# Idrisi Spatial Core

**Crate:** idrisi-spatial-core  
**Status:** Initial implementation on the Numou Geo consolidation branch.

## Purpose

This crate owns provider- and storage-independent geographic primitives. It is intentionally dependency-free and must remain independent of HTTP, SQLx/PostGIS, Tokio, map vendors, routing engines, and Numou business modules.

## Initial API

- GeoPoint: validated WGS84 latitude/longitude in decimal degrees.
- GeoDistance: spherical haversine great-circle distance in metres using the mean Earth radius constant.
- GeoBounds: inclusive latitude/longitude bounds; west greater than east represents antimeridian crossing.
- GeoRadius: inclusive spherical-radius predicate using GeoDistance.

Constructors accept latitude before longitude. GeoJSON uses the opposite positional order ([longitude, latitude]); serialization adapters must perform that conversion explicitly.

## Semantics and limitations

- Coordinates must be finite; latitude is within [-90, 90], longitude within [-180, 180].
- Distance is a spherical approximation, not ellipsoidal geodesic distance and not road-network distance.
- Radius inclusion is inclusive at the boundary.
- Bounds include their edges and support antimeridian crossing.
- This crate does not implement candidate indexes or stored-location queries. A radius predicate alone does not guarantee complete candidate retrieval.
- No coordinate formatting, logging, serialization, CRS transformation, polygon topology, grid indexing, or polyline codec is part of this initial crate.

## Verification

Run:

```sh
cargo test -p idrisi-spatial-core
cargo fmt --all -- --check
cargo clippy -p idrisi-spatial-core --all-targets -- -D warnings
```

The implementation has not been CI-verified in this change yet. These commands are acceptance checks for the pull request.
