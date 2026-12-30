#!/usr/bin/env python3
"""Ensure the Axum API router and canonical OpenAPI paths/methods agree.

The current API uses one simple Axum `.route(path, get(handler))` declaration
per route. If route registration becomes more expressive, extend this checker
rather than silently skipping declarations.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

import yaml

ROUTER_FILE = Path("crates/idrisi-api/src/main.rs")
OPENAPI_FILE = Path("api/openapi.yaml")
SUPPORTED_METHODS = {"get", "post", "put", "patch", "delete", "head", "options"}
ROUTE_PATTERN = re.compile(
    r'\.route\(\s*"([^"]+)"\s*,\s*('
    + "|".join(sorted(SUPPORTED_METHODS))
    + r')\s*\('
)


def fail(message: str) -> None:
    print(f"OpenAPI route parity check failed: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> None:
    router_source = ROUTER_FILE.read_text(encoding="utf-8")
    declarations = list(ROUTE_PATTERN.finditer(router_source))
    declared_route_calls = len(re.findall(r"\.route\s*\(", router_source))
    if declared_route_calls != len(declarations):
        fail(
            "found an Axum .route(...) declaration that this checker cannot "
            "parse; update the checker for the new registration shape"
        )

    implementation: dict[str, set[str]] = {}
    for match in declarations:
        path, method = match.groups()
        implementation.setdefault(path, set()).add(method)

    specification = yaml.safe_load(OPENAPI_FILE.read_text(encoding="utf-8"))
    documented_paths = specification.get("paths")
    if not isinstance(documented_paths, dict):
        fail("api/openapi.yaml has no valid paths mapping")

    documented: dict[str, set[str]] = {}
    for path, path_item in documented_paths.items():
        if not isinstance(path_item, dict):
            fail(f"OpenAPI path item {path!r} is not an object")
        documented[path] = {
            method
            for method in path_item
            if method in SUPPORTED_METHODS
        }

    missing_docs = sorted(
        (path, method)
        for path, methods in implementation.items()
        for method in methods - documented.get(path, set())
    )
    stale_docs = sorted(
        (path, method)
        for path, methods in documented.items()
        for method in methods - implementation.get(path, set())
    )

    if missing_docs or stale_docs:
        if missing_docs:
            fail(f"implemented routes missing from OpenAPI: {missing_docs}")
        fail(f"OpenAPI operations missing from Axum router: {stale_docs}")

    print(
        f"OpenAPI route parity passed: {sum(map(len, implementation.values()))} "
        "implemented operations match the specification."
    )


if __name__ == "__main__":
    main()
