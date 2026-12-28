//! Dependency-light geographic primitives for Idrisi.
//! Coordinates are WGS84 decimal degrees; constructors take (latitude, longitude).
//! GeoJSON adapters must explicitly serialize positions as [longitude, latitude].

use std::{error::Error, fmt};

pub const MEAN_EARTH_RADIUS_METERS: f64 = 6_371_008.8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint { latitude: f64, longitude: f64 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeoError {
    NonFiniteCoordinate, LatitudeOutOfRange, LongitudeOutOfRange,
    InvalidBounds, NonFiniteRadius, NegativeRadius,
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NonFiniteCoordinate => "coordinate must be finite",
            Self::LatitudeOutOfRange => "latitude must be within [-90, 90]",
            Self::LongitudeOutOfRange => "longitude must be within [-180, 180]",
            Self::InvalidBounds => "south latitude must not exceed north latitude",
            Self::NonFiniteRadius => "radius must be finite",
            Self::NegativeRadius => "radius must not be negative",
        };
        f.write_str(message)
    }
}
impl Error for GeoError {}

impl GeoPoint {
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, GeoError> {
        if !latitude.is_finite() || !longitude.is_finite() {
            return Err(GeoError::NonFiniteCoordinate);
        }
        if !(-90.0..=90.0).contains(&latitude) { return Err(GeoError::LatitudeOutOfRange); }
        if !(-180.0..=180.0).contains(&longitude) { return Err(GeoError::LongitudeOutOfRange); }
        Ok(Self { latitude, longitude })
    }
    pub fn latitude(self) -> f64 { self.latitude }
    pub fn longitude(self) -> f64 { self.longitude }
}

pub struct GeoDistance;
impl GeoDistance {
    /// Haversine great-circle distance in metres. This is spherical, not ellipsoidal or road distance.
    pub fn meters(a: GeoPoint, b: GeoPoint) -> f64 {
        let lat1 = a.latitude.to_radians();
        let lat2 = b.latitude.to_radians();
        let dlat = (b.latitude - a.latitude).to_radians();
        let dlon = (b.longitude - a.longitude).to_radians();
        let h = (dlat / 2.0).sin().powi(2)
            + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
        let angle = 2.0 * h.sqrt().atan2((1.0 - h).max(0.0).sqrt());
        MEAN_EARTH_RADIUS_METERS * angle
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoBounds { south: f64, north: f64, west: f64, east: f64 }
impl GeoBounds {
    /// Inclusive bounds. west > east denotes an antimeridian-crossing interval.
    pub fn new(south: f64, north: f64, west: f64, east: f64) -> Result<Self, GeoError> {
        if ![south, north, west, east].iter().all(|v| v.is_finite()) {
            return Err(GeoError::NonFiniteCoordinate);
        }
        if !(-90.0..=90.0).contains(&south) || !(-90.0..=90.0).contains(&north) {
            return Err(GeoError::LatitudeOutOfRange);
        }
        if !(-180.0..=180.0).contains(&west) || !(-180.0..=180.0).contains(&east) {
            return Err(GeoError::LongitudeOutOfRange);
        }
        if south > north { return Err(GeoError::InvalidBounds); }
        Ok(Self { south, north, west, east })
    }
    pub fn contains(&self, point: GeoPoint) -> bool {
        let lat = point.latitude >= self.south && point.latitude <= self.north;
        let lon = if self.west <= self.east {
            point.longitude >= self.west && point.longitude <= self.east
        } else {
            point.longitude >= self.west || point.longitude <= self.east
        };
        lat && lon
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoRadius { center: GeoPoint, radius_meters: f64 }
impl GeoRadius {
    pub fn new(center: GeoPoint, radius_meters: f64) -> Result<Self, GeoError> {
        if !radius_meters.is_finite() { return Err(GeoError::NonFiniteRadius); }
        if radius_meters < 0.0 { return Err(GeoError::NegativeRadius); }
        Ok(Self { center, radius_meters })
    }
    /// Inclusive exact predicate relative to Idrisi's documented spherical model.
    pub fn contains(&self, point: GeoPoint) -> bool {
        GeoDistance::meters(self.center, point) <= self.radius_meters
    }
    pub fn radius_meters(&self) -> f64 { self.radius_meters }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(lat: f64, lon: f64) -> GeoPoint { GeoPoint::new(lat, lon).unwrap() }

    #[test]
    fn validates_finite_coordinates_and_ranges() {
        assert_eq!(GeoPoint::new(f64::NAN, 0.0), Err(GeoError::NonFiniteCoordinate));
        assert_eq!(GeoPoint::new(91.0, 0.0), Err(GeoError::LatitudeOutOfRange));
        assert_eq!(GeoPoint::new(0.0, 181.0), Err(GeoError::LongitudeOutOfRange));
    }
    #[test]
    fn distance_is_zero_symmetric_and_meters() {
        let a = p(-6.2, 106.8); let b = p(-7.25, 112.75);
        assert_eq!(GeoDistance::meters(a, a), 0.0);
        assert!((GeoDistance::meters(a, b) - GeoDistance::meters(b, a)).abs() < 1e-8);
        assert!(GeoDistance::meters(a, b) > 0.0);
    }
    #[test]
    fn bounds_are_inclusive() {
        let b = GeoBounds::new(-10.0, 10.0, 100.0, 120.0).unwrap();
        assert!(b.contains(p(-10.0, 100.0)));
        assert!(b.contains(p(10.0, 120.0)));
        assert!(!b.contains(p(10.0001, 110.0)));
    }
    #[test]
    fn bounds_cross_antimeridian() {
        let b = GeoBounds::new(-10.0, 10.0, 170.0, -170.0).unwrap();
        assert!(b.contains(p(0.0, 175.0)));
        assert!(b.contains(p(0.0, -175.0)));
        assert!(!b.contains(p(0.0, 0.0)));
    }
    #[test]
    fn radius_boundary_is_inclusive_and_zero_radius_is_valid() {
        let center = p(0.0, 0.0);
        assert!(GeoRadius::new(center, 0.0).unwrap().contains(center));
        let target = p(0.0, 0.01);
        let radius = GeoDistance::meters(center, target);
        assert!(GeoRadius::new(center, radius).unwrap().contains(target));
    }
    #[test]
    fn radius_rejects_invalid_values() {
        let center = p(0.0, 0.0);
        assert_eq!(GeoRadius::new(center, -1.0).unwrap_err(), GeoError::NegativeRadius);
        assert_eq!(GeoRadius::new(center, f64::INFINITY).unwrap_err(), GeoError::NonFiniteRadius);
    }
}
