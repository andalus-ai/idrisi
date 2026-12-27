import test from "node:test";
import assert from "node:assert/strict";
import {
  IdrisiClient,
  IdrisiError,
  createMapLibreVectorSource,
  createMapLibreTransformRequest,
} from "../dist/index.js";

const dataset = {
  id: "d1",
  slug: "bandung",
  name: "Bandung",
  description: null,
  domain: "roads",
  status: "published",
  created_at: "2026-01-01",
  updated_at: "2026-01-01",
};

const tileCatalog = {
  dataset_id: "d1",
  dataset_slug: "bandung",
  dataset_name: "Bandung",
  domain: "roads",
  version: "v1",
  published_at: null,
  feature_count: null,
  source_checksum: null,
  attribution: "OpenStreetMap",
  tilejson_base: "/tiles",
  sources: [],
};

test("normalizes URL, supports pagination, and attaches dynamic bearer token", async () => {
  let seen;
  const client = new IdrisiClient({
    baseUrl: "https://maps.example.test/api/idrisi///",
    tokenProvider: () => "new-token",
    fetch: async (url, init) => {
      seen = { url: String(url), headers: new Headers(init?.headers) };
      return Response.json([dataset]);
    },
  });
  assert.deepEqual(await client.listDatasets({ limit: 25, offset: 50 }), [dataset]);
  assert.equal(seen.url, "https://maps.example.test/api/idrisi/v1/catalog/datasets?limit=25&offset=50");
  assert.equal(seen.headers.get("authorization"), "Bearer new-token");
});

test("preserves no-argument listDatasets compatibility", async () => {
  let urlSeen;
  const client = new IdrisiClient({
    baseUrl: "https://maps.example.test",
    fetch: async (url) => {
      urlSeen = String(url);
      return Response.json([dataset]);
    },
  });
  assert.deepEqual(await client.listDatasets(), [dataset]);
  assert.equal(urlSeen, "https://maps.example.test/v1/catalog/datasets");
});

test("encodes identifiers and reports HTTP errors", async () => {
  let urlSeen;
  const client = new IdrisiClient({
    baseUrl: "http://localhost:8080",
    fetch: async (url) => {
      urlSeen = String(url);
      return new Response("missing", { status: 404, statusText: "Not Found" });
    },
  });
  await assert.rejects(
    client.getDataset("bad/id"),
    (error) => error instanceof IdrisiError && error.status === 404 && error.responseBody === "missing",
  );
  assert.ok(urlSeen.endsWith("/v1/catalog/datasets/bad%2Fid"));
});

test("gets dataset tile catalog by slug", async () => {
  let urlSeen;
  const client = new IdrisiClient({
    baseUrl: "https://maps.example.test/api/idrisi",
    fetch: async (url) => {
      urlSeen = String(url);
      return Response.json(tileCatalog);
    },
  });
  assert.deepEqual(await client.getDatasetTileCatalog("bandung city"), tileCatalog);
  assert.equal(urlSeen, "https://maps.example.test/api/idrisi/v1/catalog/datasets/bandung%20city/tile-catalog");
});

test("validates pagination values before making a request", async () => {
  let called = false;
  const client = new IdrisiClient({
    baseUrl: "https://maps.example.test",
    fetch: async () => {
      called = true;
      return Response.json([]);
    },
  });
  await assert.rejects(client.listDatasets({ limit: -1 }), /limit must be a non-negative integer/);
  await assert.rejects(client.listDatasets({ offset: 1.5 }), /offset must be a non-negative integer/);
  assert.equal(called, false);
});

test("creates vector tile source on Iket public prefix", () => {
  const client = new IdrisiClient({
    baseUrl: "https://maps.example.test/api/idrisi",
    fetch: async () => Response.json({}),
  });
  assert.deepEqual(
    createMapLibreVectorSource(client, "osm_roads", { minzoom: 5, maxzoom: 18 }),
    {
      type: "vector",
      tiles: ["https://maps.example.test/api/idrisi/tiles/osm_roads/{z}/{x}/{y}"],
      minzoom: 5,
      maxzoom: 18,
    },
  );
});

test("rejects empty base URL", () => {
  assert.throws(() => new IdrisiClient({ baseUrl: " " }), /baseUrl is required/);
});

test("MapLibre transform is synchronous and carries current static token", () => {
  const client = new IdrisiClient({
    baseUrl: "https://maps.example.test",
    token: "initial",
    fetch: async () => Response.json({}),
  });
  const transform = createMapLibreTransformRequest(client);
  assert.equal(transform("https://maps.example.test/tile").headers.authorization, "Bearer initial");
  client.setToken("rotated");
  assert.equal(transform("https://maps.example.test/tile").headers.authorization, "Bearer rotated");
});
