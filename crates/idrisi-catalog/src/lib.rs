//! Stable, infrastructure-independent catalog response contracts.
//!
//! HTTP routing and SQL row projections belong to service adapters. This crate
//! contains only the serializable catalog vocabulary shared by those adapters.

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DatasetSummary {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub domain: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DatasetTileCatalog {
    pub dataset_id: Uuid,
    pub dataset_slug: String,
    pub dataset_name: String,
    pub domain: String,
    pub version: String,
    pub published_at: Option<DateTime<Utc>>,
    pub feature_count: Option<i64>,
    pub source_checksum: Option<String>,
    pub attribution: String,
    pub tilejson_base: String,
    pub sources: Vec<TileSource>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TileSource {
    pub layer_id: Uuid,
    pub layer_slug: String,
    pub name: String,
    pub chart_domain: String,
    pub geometry_type: Option<String>,
    pub min_zoom: i16,
    pub max_zoom: i16,
    pub tile_source: String,
    pub tilejson_url: String,
    pub attribution: String,
    pub style: Value,
}

/// Resolve a catalog layer to a known Martin source.
///
/// Explicit metadata takes precedence over legacy slug aliases. Unknown values
/// are rejected instead of being interpolated into a database or URL identifier.
pub fn tile_source_for_layer(slug: &str, metadata: &Value) -> Option<&'static str> {
    if let Some(source) = metadata.get("tile_source").and_then(Value::as_str) {
        return match source {
            "osm_roads" => Some("osm_roads"),
            "osm_places" => Some("osm_places"),
            "osm_buildings" => Some("osm_buildings"),
            "osm_water" => Some("osm_water"),
            _ => None,
        };
    }

    match slug {
        "roads" | "osm_roads" => Some("osm_roads"),
        "places" | "osm_places" | "pois" => Some("osm_places"),
        "buildings" | "osm_buildings" => Some("osm_buildings"),
        "water" | "osm_water" => Some("osm_water"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::tile_source_for_layer;
    use serde_json::json;

    #[test]
    fn resolves_legacy_layer_aliases() {
        assert_eq!(
            tile_source_for_layer("roads", &json!({})),
            Some("osm_roads")
        );
        assert_eq!(
            tile_source_for_layer("pois", &json!({})),
            Some("osm_places")
        );
        assert_eq!(
            tile_source_for_layer("buildings", &json!({})),
            Some("osm_buildings")
        );
        assert_eq!(
            tile_source_for_layer("water", &json!({})),
            Some("osm_water")
        );
    }

    #[test]
    fn explicit_allowlisted_metadata_takes_precedence() {
        assert_eq!(
            tile_source_for_layer("custom", &json!({"tile_source": "osm_water"})),
            Some("osm_water")
        );
    }

    #[test]
    fn rejects_unknown_or_untrusted_source_identifiers() {
        assert_eq!(
            tile_source_for_layer("custom", &json!({"tile_source": "private_schema.secret"})),
            None
        );
        assert_eq!(tile_source_for_layer("unknown", &json!({})), None);
    }
}
