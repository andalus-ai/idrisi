# Initial API Contracts

This document establishes the API contract policy and explains the initial public surface. The machine-readable, canonical OpenAPI 3.1 document for the currently implemented catalog and tile endpoints is [`schemas/openapi/idrisi-v1.yaml`](../../schemas/openapi/idrisi-v1.yaml). Keep this document aligned with that specification; do not maintain independent endpoint or schema definitions in SDK repositories.

Iket is the public gateway. Clients reach the configured public prefix on Iket, which routes control-plane requests to the private Idrisi domain API and vector-tile requests directly to the private Martin service. Iket handles edge authentication and traffic policies when explicitly configured; Idrisi remains responsible for domain validation and tenant/resource authorization. Never trust identity headers supplied directly by clients.

## Contract source of truth

- OpenAPI version: 3.1.0.
- Canonical file: `schemas/openapi/idrisi-v1.yaml`.
- The `servers` entry is an example deployment URL. SDKs must allow the base URL to be configured.
- Idrisi owns the contract. TypeScript, Java, Dart, and other SDKs consume a pinned version of this document or a published contract artifact.
- Generated code must be reproducible and isolated from hand-written SDK facades.
- Do not add an SDK operation until its endpoint and response semantics are present in the canonical contract and implemented by the service or gateway.
- Authentication is deployment-specific gateway policy. Do not assume a universal API-key or bearer-token requirement from this document alone.

The Rust response types for dataset summaries and tile catalogs live in the infrastructure-independent `idrisi-catalog` crate. The API adapter maps its SQLx row projections into these shared contracts; clients continue to receive the same JSON field names and shapes. The tile-source allowlist is also implemented and tested in that crate.

## Implemented catalog endpoints

| Method | Path | Purpose |
|---|---|---|
| GET | `/v1/catalog/datasets` | List published catalog datasets |
| GET | `/v1/catalog/datasets/{dataset_id}` | Retrieve a published dataset by UUID |
| GET | `/v1/catalog/datasets/{dataset_slug}/tile-catalog` | Resolve the published dataset version and approved tile sources |

The dataset listing accepts optional `limit` and `offset` query parameters. The default limit is 50; the server clamps the limit to 1–100 and defaults offset to 0. Results are a JSON array, ordered by `name ASC, id ASC`. Public listing and lookup expose published datasets only. An unpublished dataset is indistinguishable from an unknown ID and returns 404.

## Vector tile delivery

Martin is the internal MVT engine. It is not a public gateway and its port must remain private. Iket routes the public tile prefix to Martin directly to avoid copying high-volume binary tile payloads through the Rust catalog API.

| Public method | Public path | Upstream |
|---|---|---|
| GET | `/tiles/{source}` | Martin TileJSON `/{source}` |
| GET | `/tiles/{source}/{z}/{x}/{y}` | Martin MVT `/{source}/{z}/{x}/{y}` |

The public paths above are relative to the configured Iket prefix. For example, a deployment with prefix `/api/idrisi` exposes `/api/idrisi/tiles/{source}`.

- Tile matrix is WebMercatorQuad / XYZ unless a source explicitly documents otherwise.
- MVT responses are binary protobuf; clients should use TileJSON metadata to discover layer names, bounds, zoom range, and tile URL.
- Only PostGIS tables in the dedicated `tiles` schema are eligible for automatic publication.
- Martin uses a dedicated read-only database role. Never connect Martin with the catalog migration owner in production.
- Do not publish catalog tables or arbitrary application schemas as tile sources.
- Source identifiers are allowlisted: `osm_roads`, `osm_places`, `osm_buildings`, and `osm_water`.
- Tile routes require Iket authentication/policy consistent with the dataset's visibility. Martin itself does not provide Idrisi tenant authorization.

The tile endpoints are an engine integration contract, not a claim that production Indonesia tile data is already loaded. The `tiles` schema is initially empty.

## Planned endpoints (not yet part of the v1 OpenAPI contract)

| Method | Path | Purpose |
|---|---|---|
| GET | `/v1/datasets` | Discover published datasets |
| GET | `/v1/layers` | Discover available layers |
| GET | `/v1/geocode/search` | Forward geocoding |
| GET | `/v1/geocode/reverse` | Reverse geocoding |
| POST | `/v1/routes` | Route calculation |
| POST | `/v1/matrix` | Bounded origin/destination matrix |
| GET | `/v1/places/nearby` | Nearby feature search |
| POST | `/v1/geofences` | Create/manage authorized geofences |
| GET | `/v1/elevation` | Elevation lookup/profile |
| GET | `/v1/offline/packages` | List regional packages |
| GET | `/v1/offline/packages/{id}` | Package manifest and metadata |
| GET | `/v1/offline/packages/{id}/download` | Package artifact delivery |

PMTiles may be served as a static archive with range requests rather than unpacked into individual XYZ endpoints.

## Future API design guidance

### Route request (conceptual; not implemented)

```json
{
  "coordinates": [[106.8272, -6.1754], [107.6098, -6.9147]],
  "profile": "car",
  "alternatives": 0,
  "units": "kilometers",
  "dataset_version": "optional-pinned-version"
}
```

A route response should expose normalized geometry, distance, duration, legs, maneuvers/instructions when requested, warnings, and the routing dataset/graph version. Do not leak raw Valhalla response objects as the public contract.

### Geocoding (conceptual; not implemented)

Search supports query text, optional geographic bias/bounds, language, result limit, and dataset/provider preferences where authorized. Reverse lookup accepts a coordinate and optional zoom/detail hint. Results include a stable Idrisi result ID, label, coordinate, feature type, confidence where meaningful, source attribution, and data version.

### Dataset and layer discovery

Dataset records expose ID, name, domain, provider, version, extent, temporal coverage, CRS, license, attribution, status, and update timestamp. Layer records reference a dataset version and include type, style reference, zoom/scale limits, and access policy.

## Error handling and status codes

The currently implemented Rust catalog handlers return HTTP status codes for common failures. They do not yet emit a shared structured JSON error envelope. SDKs must preserve HTTP status and response body without assuming a stable machine-readable error code until that envelope is implemented and added to OpenAPI.

Never return stack traces, database errors, credentials, or upstream provider errors to clients.

## API versioning

- Additive optional fields may be introduced within a version when compatibility is preserved.
- Breaking changes require a new version or an explicitly documented migration.
- Publish OpenAPI documents and representative examples.
- Maintain contract tests for gateway and adapters.
- Update the canonical OpenAPI file in the same change as a handler contract change.
- Run an OpenAPI 3.1 validator in CI and review generated SDK diffs before release.

## Version-aware tile catalog

The catalog API exposes the currently published version and only its registered, enabled tile layers. The response is a discovery document for clients; it does not proxy tile bytes. Each source includes its stable Martin source ID, TileJSON URL, layer zoom limits, geometry type, style metadata, and attribution. Clients should consume these URLs rather than hard-code Martin table names.

The API resolves the version from the dataset's currently `published` version row and only returns layers registered in `layers` with `is_enabled = true`. A layer's optional `metadata.tile_source` must match the server-side allowlist (`osm_roads`, `osm_places`, `osm_buildings`, `osm_water`). For the initial OSM pilot, the layer slug may also map to one of those four known sources. Unknown or arbitrary table names are never passed through to Martin.

Martin remains private and reads only the `tiles` schema through `martin_tiles`. The publisher performs the transactional physical table swap into stable names in that schema. Consequently, the tile URL remains stable across dataset version changes; the catalog endpoint communicates which published version currently backs those stable sources. Clients needing reproducible historical maps must pin/archive a separate versioned tile package rather than assume that a stable live Martin URL serves old versions.
