# Initial API Contracts

This document establishes proposed public API shapes. Exact OpenAPI schemas will be added before the first API release.

Iket is the public gateway. Clients reach the configured public prefix on Iket, which routes control-plane requests to the private Idrisi domain API and vector-tile requests directly to the private Martin service. Iket handles edge authentication and traffic policies when explicitly configured; Idrisi remains responsible for domain validation and tenant/resource authorization. Never trust identity headers supplied directly by clients.

## Principles

- Base path: `/v1` for Idrisi domain APIs.
- JSON for control-plane and feature APIs; standard binary/media responses for tiles and package downloads.
- WGS 84 longitude/latitude for GeoJSON-facing coordinate values.
- Explicit units, coordinate order, CRS, dataset version, and timestamps.
- Stable Idrisi response types independent of backend engines.
- Consistent errors with a machine-readable code, human-readable message, request ID, and optional validation details.
- Bound all list sizes, geometry sizes, matrix dimensions, and execution time.

The Rust response types for dataset summaries and tile catalogs live in the infrastructure-independent `idrisi-catalog` crate. The API adapter maps its SQLx row projections into these shared contracts; clients continue to receive the same JSON field names and shapes. The tile-source allowlist is also implemented and tested in that crate.

## Implemented catalog endpoints

| Method | Path | Purpose |
|---|---|---|
| GET | `/v1/catalog/datasets` | List catalog datasets |
| GET | `/v1/catalog/datasets/{dataset_id}` | Retrieve a dataset |
| GET | `/v1/catalog/datasets/{dataset_slug}/tile-catalog` | Resolve the published dataset version and approved tile sources |

### Dataset listing

`GET /v1/catalog/datasets` accepts optional query parameters:

| Parameter | Default | Constraint | Meaning |
|---|---:|---:|---|
| `limit` | 50 | 1–100 (values above 100 are capped) | Maximum number of datasets returned |
| `offset` | 0 | Unsigned 32-bit integer | Number of rows skipped |

The response remains a JSON array of dataset summaries for compatibility with the initial client. Results use a deterministic `name ASC, id ASC` ordering so offset pagination does not reorder equal-name rows between requests. Invalid non-integer or negative values are rejected by query deserialization. The API intentionally bounds the default and maximum result size; cursor pagination can be introduced as a separately versioned contract if catalog scale later makes offsets unsuitable.

Example:

```http
GET /v1/catalog/datasets?limit=25&offset=50
```

## Vector tile delivery

Martin is the internal MVT engine. It is not a public gateway and its port must remain private. Iket routes the public tile prefix to Martin directly to avoid copying high-volume binary tile payloads through the Rust catalog API.

| Public method | Public path | Upstream |
|---|---|---|
| GET | `/api/idrisi/tiles/{source}` | Martin TileJSON `/{source}` |
| GET | `/api/idrisi/tiles/{source}/{z}/{x}/{y}` | Martin MVT `/{source}/{z}/{x}/{y}` |

- Tile matrix is WebMercatorQuad / XYZ unless a source explicitly documents otherwise.
- MVT responses are binary protobuf; clients should use TileJSON metadata to discover layer names, bounds, zoom range, and tile URL.
- Only PostGIS tables in the dedicated `tiles` schema are eligible for automatic publication.
- Martin uses a dedicated read-only database role. Never connect Martin with the catalog migration owner in production.
- Do not publish catalog tables or arbitrary application schemas as tile sources.
- Source identifiers are derived from Martin's configured table discovery; Idrisi will add stable catalog-to-tile source mapping before the first public data release.
- Tile routes require Iket authentication/policy consistent with the dataset's visibility. Martin itself does not provide Idrisi tenant authorization.

The tile endpoints are an engine integration contract, not a claim that production Indonesia tile data is already loaded. The `tiles` schema is initially empty.

## Planned endpoints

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

## Route request (conceptual)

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

## Geocoding

Search supports query text, optional geographic bias/bounds, language, result limit, and dataset/provider preferences where authorized. Reverse lookup accepts a coordinate and optional zoom/detail hint. Results include a stable Idrisi result ID, label, coordinate, feature type, confidence where meaningful, source attribution, and data version.

## Dataset and layer discovery

Dataset records expose ID, name, domain, provider, version, extent, temporal coverage, CRS, license, attribution, status, and update timestamp. Layer records reference a dataset version and include type, style reference, zoom/scale limits, and access policy.

## Error format (conceptual)

```json
{
  "error": {
    "code": "INVALID_COORDINATE",
    "message": "Coordinate is outside the supported range.",
    "request_id": "req_...",
    "details": []
  }
}
```

Never return stack traces, database errors, credentials, or upstream provider errors to clients.

## API versioning

- Additive optional fields may be introduced within a version when compatibility is preserved.
- Breaking changes require a new version or an explicitly documented migration.
- Publish OpenAPI documents and representative examples.
- Maintain contract tests for gateway and adapters.

## Version-aware tile catalog

The catalog API exposes the currently published version and only its registered, enabled tile layers:

The response is a discovery document for clients; it does not proxy tile bytes. Each source includes its stable Martin source ID, TileJSON URL, layer zoom limits, geometry type, style metadata, and attribution. Clients should consume these URLs rather than hard-code Martin table names.

The API resolves the version from the dataset's currently `published` version row and only returns layers registered in `layers` with `is_enabled = true`. A layer's optional `metadata.tile_source` must match the server-side allowlist (`osm_roads`, `osm_places`, `osm_buildings`, `osm_water`). For the initial OSM pilot, the layer slug may also map to one of those four known sources. Unknown or arbitrary table names are never passed through to Martin.

Example response (illustrative values):

```json
{
  "dataset_id": "00000000-0000-0000-0000-000000000001",
  "dataset_slug": "bandung-osm",
  "dataset_name": "Bandung OpenStreetMap",
  "domain": "roads",
  "version": "ingest-...",
  "published_at": "2026-11-15T00:00:00Z",
  "feature_count": 123456,
  "source_checksum": "sha256:...",
  "attribution": "© OpenStreetMap contributors",
  "tilejson_base": "/api/idrisi/tiles",
  "sources": [
    {
      "layer_slug": "roads",
      "tile_source": "osm_roads",
      "tilejson_url": "/api/idrisi/tiles/osm_roads",
      "min_zoom": 0,
      "max_zoom": 14
    }
  ]
}
```

Martin remains private and reads only the `tiles` schema through `martin_tiles`. The publisher performs the transactional physical table swap into stable names in that schema. Consequently, the tile URL remains stable across dataset version changes; the catalog endpoint communicates which published version currently backs those stable sources. Clients needing reproducible historical maps must pin/archive a separate versioned tile package rather than assume that a stable live Martin URL serves old versions.
