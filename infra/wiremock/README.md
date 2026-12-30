# Social API WireMock

Initialize the root Compose environment with `sh scripts/ensure-compose-env.sh`, then start the
`social-mocks` profile with `just infra-up` or `docker compose --profile social-mocks up -d social-api-wiremock`.

Use `http://localhost:8089` from the host and `http://social-api-wiremock:8080` from containers on
the `profiletailors` network. Configure the Hub's base URLs in `apps/hub/.env`:

```dotenv
LINKEDIN_BASE_URL=http://localhost:8089
LINKEDIN_TOKEN_BASE_URL=http://localhost:8089
LINKEDIN_AUTHORIZATION_BASE_URL=http://localhost:8089
LINKEDIN_WIREMOCK_CLIENT_ID=wiremock-linkedin-client
LINKEDIN_WIREMOCK_CLIENT_SECRET=wiremock-linkedin-secret
THREADS_API_BASE_URL=http://localhost:8089
THREADS_AUTHORIZATION_BASE_URL=http://localhost:8089
THREADS_WIREMOCK_CLIENT_ID=wiremock-threads-client
THREADS_WIREMOCK_CLIENT_SECRET=wiremock-threads-secret
```

The mappings cover LinkedIn authorization, token exchange, user profile (with picture), post creation, image upload,
and selected error responses. Threads mappings cover authorization, token exchange, profile lookup,
container creation/status, publishing, and selected error responses. They provide deterministic
development responses; they do not emulate every provider behavior. The `*_WIREMOCK_CLIENT_*`
values are dummy credentials. Keep live provider secrets in `LINKEDIN_CLIENT_*` and `THREADS_CLIENT_*`;
the adapters never send those values to WireMock.

When a Hub container uses the Compose network, replace only the server-side API and token bases with
`social-api-wiremock:8080`. Keep the authorization bases at `http://localhost:8089`: the browser
follows those URLs from the host. The LinkedIn upload mappings build upload URLs from the request
origin so uploads stay on the same WireMock instance.

The publishing driver `simulated` is separate and makes no HTTP requests.

## Profile pictures

Each profile mapping returns the member's picture inline, as a `data:image/svg+xml;base64,…` URI,
so the avatar shows in the channel list, the composer and the post previews. An inline image works
whether the Hub runs on the host or in a container: a URL such as `http://social-api-wiremock:8080/…`
would be unreachable from the browser.

The Hub keeps a picture only when it is an `https://` URL, or an inline `data:image/` URI from a
provider base that resolves to local WireMock (`publishing::infrastructure::profile_picture`). A live
provider can never store an inline image.

The readable source of each picture lives in `__files/<provider>-profile-pic.svg`. After editing one,
embed it again in its mapping (here, Threads):

```sh
node -e '
const fs = require("fs");
const [svg, mapping, field] = process.argv.slice(1);
const json = JSON.parse(fs.readFileSync(mapping, "utf8"));
json.response.jsonBody[field] = "data:image/svg+xml;base64," + fs.readFileSync(svg).toString("base64");
fs.writeFileSync(mapping, JSON.stringify(json, null, 2) + "\n");
' infra/wiremock/__files/threads-profile-pic.svg \
  infra/wiremock/mappings/threads/073-user-profile.json threads_profile_picture_url
```

`tests/scripts/compose-infra.test.mjs` fails when a mapping and its SVG drift apart.

## Simulating a new provider

Follow these steps when you integrate another network (for example Bluesky, X or Instagram).

### 1. Write the mappings

Create one folder per provider, `mappings/<provider>/`, and one mapping per endpoint. Name each file
`NNN-<endpoint>.json`. The number only orders the files: follow the existing folders, with error
responses first (`005`–`010`), then authorization, uploads, profile and token endpoints, and the
publishing steps. Which mapping answers is decided by `priority`, not by the file name.

WireMock picks the mapping with the **lowest** `priority` among those that match, so an error mapping
(`5`) must match something the success mapping (`10`) does not: a specific token such as
`Bearer invalid-token`, or a marker in the body or path. Copy the request shape from the provider's
documentation: method, `urlPath` or `urlPathPattern`, required headers, query parameters and form
fields. Match loosely (`"matches": ".+"`) on values that change on each run.

Each provider needs at least:

1. **Authorization**: a `302` back to `redirect_uri` with `code` and the same `state`. See
   `linkedin/072-oauth-authorization.json`; restrict `redirect_uri` to local hosts.
2. **Token exchange** (and refresh, if the provider has it): return a `mock-<provider>-…` token and
   an `expires_in`.
3. **Profile**: a stable `id`, a `name`, and an inline picture (see [Profile pictures](#profile-pictures)).
   Draw the SVG in `__files/<provider>-profile-pic.svg`, embed it, and add the pair to the test in
   `tests/scripts/compose-infra.test.mjs`.
4. **Publishing**: every request in the provider's publish flow, returning the ids the next step needs.
5. **Errors**: at least an invalid token and a rate limit, so the Hub's retry and reconnect paths can
   be tried locally.

Enable `"transformers": ["response-template"]` only on mappings that use Handlebars (random tokens,
`{{request.baseUrl}}`, echoing `state`). The container already starts with
`--global-response-templating`.

### 2. Check the mappings by hand

The container reads `mappings/` at startup; reload them after adding or editing files:

```sh
curl -s -X POST http://localhost:8089/__admin/mappings/reset
curl -s http://localhost:8089/__admin/mappings | jq '.mappings | length'
curl -s http://localhost:8089/__admin/requests/unmatched | jq '.requests[].request.url'
```

`__admin/requests/unmatched` lists the requests that no mapping matched, and
`__admin/requests` lists everything the Hub sent.

### 3. Point the Hub at WireMock

The Hub decides per provider whether it talks to the live API or to WireMock: every base URL of a
provider must be either an allowed `https://` provider host or a local host (`localhost`,
`127.0.0.1`, `wiremock`, `social-api-wiremock`) over `http://` (`publishing::infrastructure`). When
all of them are local, the provider uses its `*_WIREMOCK_CLIENT_*` credentials. For a new provider:

1. Add its section to `apps/hub/src/config/services.rs`: driver, live client id and secret, WireMock
   client id and secret, redirect URI, API base and authorization base.
2. Add a `<provider>_api_base` and a `<provider>_authorization_base` next to the Threads ones in
   `publishing/infrastructure.rs`, each listing the provider's real hosts. Pass every incoming
   picture through `profile_picture`.
3. Put the adapter in its own module, as `publishing/threads.rs` does. Today the code chooses between
   the two networks with `threads: bool`; the third provider is the time to turn it into an enum.
4. Document the variables in `apps/hub/.env.example` and in the `dotenv` block at the top of this
   file, and export them in the `SAAS_SMOKE_SOCIAL=wiremock` branch of `scripts/pt-hub-smoke.sh`.

### 4. Test it

- **Rust**: point the adapter at the in-process mock server in `apps/hub/src/publishing/tests.rs`
  (`MockServer::start()`), the same way `threads_profile_details_*` does. Those tests do not need the
  container.
- **End to end**: extend `e2e/social-wiremock.spec.mjs`, which connects the account, publishes and
  reads the WireMock request journal. Run it with
  `SAAS_SMOKE_SOCIAL=wiremock SAAS_SMOKE_GREP=WireMock pnpm test:e2e` after `just infra-up`.
