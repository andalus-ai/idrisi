//! Provider- and storage-independent ingestion job domain types.
//!
//! This crate owns job lifecycle concepts and lease timing invariants. Database
//! projections, SQL statements, and worker process configuration remain in
//! their respective adapters and binaries.

use std::time::Duration;

/// A durable stage in the ingestion/publication lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStage {
    Acquiring,
    Checksum,
    Inspecting,
    Importing,
    Validating,
    Publishing,
}

/// Validated timing policy shared by every process that claims leased jobs.
///
/// A heartbeat is required to run at no more than half the lease duration. This
/// leaves time for transient scheduling/database delays before ownership expires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeasePolicy {
    lease_duration: Duration,
    heartbeat_interval: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeasePolicyError {
    InvalidLeaseDuration,
    InvalidHeartbeatInterval,
}

impl std::fmt::Display for LeasePolicyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLeaseDuration => {
                write!(formatter, "lease duration must be between 1 second and 24 hours")
            }
            Self::InvalidHeartbeatInterval => {
                write!(
                    formatter,
                    "heartbeat interval must be positive and no more than half the lease"
                )
            }
        }
    }
}

impl std::error::Error for LeasePolicyError {}

impl LeasePolicy {
    pub fn new(
        lease_duration: Duration,
        heartbeat_interval: Duration,
    ) -> Result<Self, LeasePolicyError> {
        if lease_duration < Duration::from_secs(1)
            || lease_duration > Duration::from_secs(24 * 60 * 60)
        {
            return Err(LeasePolicyError::InvalidLeaseDuration);
        }
        if heartbeat_interval.is_zero()
            || heartbeat_interval.saturating_mul(2) > lease_duration
        {
            return Err(LeasePolicyError::InvalidHeartbeatInterval);
        }

        Ok(Self {
            lease_duration,
            heartbeat_interval,
        })
    }

    pub fn lease_duration(self) -> Duration {
        self.lease_duration
    }

    pub fn heartbeat_interval(self) -> Duration {
        self.heartbeat_interval
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_lease_with_safe_heartbeat_headroom() {
        let policy = LeasePolicy::new(Duration::from_secs(300), Duration::from_secs(30))
            .expect("valid lease policy");

        assert_eq!(policy.lease_duration(), Duration::from_secs(300));
        assert_eq!(policy.heartbeat_interval(), Duration::from_secs(30));
    }

    #[test]
    fn rejects_zero_and_overlong_leases() {
        assert_eq!(
            LeasePolicy::new(Duration::ZERO, Duration::from_secs(1)),
            Err(LeasePolicyError::InvalidLeaseDuration)
        );
        assert_eq!(
            LeasePolicy::new(Duration::from_secs(24 * 60 * 60 + 1), Duration::from_secs(1)),
            Err(LeasePolicyError::InvalidLeaseDuration)
        );
    }

    #[test]
    fn rejects_heartbeat_without_sufficient_lease_headroom() {
        assert_eq!(
            LeasePolicy::new(Duration::from_secs(30), Duration::from_secs(16)),
            Err(LeasePolicyError::InvalidHeartbeatInterval)
        );
        assert_eq!(
            LeasePolicy::new(Duration::from_secs(30), Duration::ZERO),
            Err(LeasePolicyError::InvalidHeartbeatInterval)
        );
    }
}
