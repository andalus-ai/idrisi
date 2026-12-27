# ADR 0002: Extract shared catalog contracts from the HTTP adapter

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

The API crate owns both HTTP/database integration and the serialized dataset/tile-catalog response types. That makes SDKs and future services depend on an Axum/SQLx service crate merely to share the catalog vocabulary. The layer-to-Martin source allowlist is also embedded in the HTTP adapter even though it is deterministic catalog policy.

## Decision

Introduce the dependency-light `idrisi-catalog` crate to own:
- Serializable `DatasetSummary`, `DatasetTileCatalog`, and `TileSource` contracts.
- The deterministic, allowlisted layer-to-tile-source resolver.

Keep Axum handlers, query parsing, SQLx row projections, SQL queries, and conversion from database records to response contracts in `idrisi-api`. The catalog crate must not depend on HTTP frameworks, SQLx, PostGIS, Tokio, or a specific provider client.

## Consequences

- Other Rust services and SDK tooling can reuse the response vocabulary without depending on the API server.
- The API response field names and JSON shapes remain unchanged.
- Tile-source allowlist behavior is tested independently of the HTTP and database layers.
- Database schema evolution remains an adapter concern; public catalog contracts are changed deliberately and reviewed for compatibility.

## Constraints

Do not move SQL queries, SQLx row projections, HTTP handlers, database transactions, or runtime configuration into `idrisi-catalog`. Keep this crate focused on shared catalog semantics and serialized contracts.
