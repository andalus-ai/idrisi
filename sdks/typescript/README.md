# Idrisi TypeScript SDK

Provider-neutral TypeScript client for applications consuming Idrisi through the public Iket prefix. The core package has no MapLibre dependency and uses the standard Fetch API.

## Install and test

```sh
cd sdks/typescript
npm install
npm test
```

## Catalog and TileJSON

```ts
import { IdrisiClient } from "@andalus-ai/idrisi";

const idrisi = new IdrisiClient({
  baseUrl: "https://maps.example.com/api/idrisi",
  tokenProvider: async () => authSession.getAccessToken(),
});

const page = await idrisi.listDatasets({ limit: 25, offset: 0 });
const dataset = await idrisi.getDataset(page[0].id);
const tileCatalog = await idrisi.getDatasetTileCatalog(dataset.slug);
const tileJson = await idrisi.getTileJson("osm_roads");
```

The client exposes the implemented OpenAPI catalog operations: `listDatasets`, `getDataset`, and `getDatasetTileCatalog`, plus TileJSON retrieval. Dataset listing accepts optional `limit` and `offset`; omitting the options preserves the original no-argument call. The server defaults to 50 records and clamps page size to 1..100.

Pass an AbortSignal as the final argument to catalog and TileJSON methods. Non-2xx responses throw `IdrisiError` with status, URL, and response body. Avoid logging response bodies indiscriminately. Authentication is deployment-specific gateway policy; configure a token only when the deployment requires it.

## MapLibre adapter

```ts
import {
  IdrisiClient,
  createMapLibreVectorSource,
  createMapLibreTransformRequest,
} from "@andalus-ai/idrisi";

const client = new IdrisiClient({
  baseUrl: "https://maps.example.com/api/idrisi",
  token: authSession.getAccessToken(),
});
const metadata = await client.getTileJson("osm_roads");
const source = createMapLibreVectorSource(client, "osm_roads", metadata);
const map = new maplibregl.Map({
  container: "map",
  style: {
    version: 8,
    sources: { roads: source },
    layers: [{
      id: "roads",
      type: "line",
      source: "roads",
      "source-layer": "osm_roads",
      paint: { "line-color": "#d8b98a", "line-width": 2 },
    }],
  },
  transformRequest: createMapLibreTransformRequest(client),
});
```

The source URL is generated from the configured public Iket prefix instead of trusting TileJSON URLs that may expose Martin's private hostname. MapLibre's request-transform hook is synchronous: it uses the current static token set on the client. When an application refreshes credentials, call `client.setToken(newToken)` before subsequent tile requests. The asynchronous `tokenProvider` is used for SDK Fetch calls, not for MapLibre's synchronous tile hook. Confirm Iket maps `/tiles/{source}/{z}/{x}/{y}` to the corresponding Martin endpoint.

## Contract and scope

The canonical contract is `schemas/openapi/idrisi-v1.yaml` (OpenAPI 3.1). The SDK's operation names and response types track its implemented operations. OpenAPI operation identifiers provide stable names for operations used by tooling and client generation. <https://spec.openapis.org/oas/v3.1.0>

Routing, geocoding, raster, offline packages, and mutations are intentionally omitted until stable server contracts exist. Node.js 20+ and TypeScript 5.8+ are used for development; browser clients require Fetch API support. This package is an in-repository preview, not published to npm. License is UNLICENSED pending repository licensing decisions.
