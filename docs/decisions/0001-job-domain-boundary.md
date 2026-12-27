# ADR 0001: Separate job lifecycle policy from ingestion adapters

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

The ingestion worker and dataset publisher share job lifecycle concepts and lease timing rules. Before this change, `JobStage` lived in the PostgreSQL repository module, and each executable independently validated the lease/heartbeat relationship. This coupled a domain concept to the SQL adapter and allowed validation rules to drift between processes.

## Decision

Introduce the dependency-light `idrisi-jobs` crate as the owner of provider- and storage-independent job concepts:

- `JobStage` represents lifecycle stages without depending on SQLx, PostgreSQL, Tokio, or a provider SDK.
- `LeasePolicy` validates the shared lease and heartbeat timing invariant.
- PostgreSQL-specific stage-to-column-value mapping remains in `idrisi-ingestion::repository`.
- Environment parsing, process configuration, polling, and execution remain in the worker and publisher binaries.

The ingestion crate depends on the domain crate. The domain crate does not depend on ingestion or infrastructure crates.

## Consequences

- Worker and publisher use one lease validation policy.
- Domain lifecycle types can be tested without a database or external process.
- The existing repository module re-exports `JobStage` to avoid unnecessary call-site churn.
- Future job handlers can reuse the policy without importing PostgreSQL implementation details.

## Constraints

Do not move SQL queries, SQLx row projections, environment access, process execution, or network clients into `idrisi-jobs`. Keep the crate dependency-light and focused on job semantics.
