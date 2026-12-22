# Social API WireMock

Initialize the root Compose environment with `sh scripts/ensure-compose-env.sh`, then start the
`social-mocks` profile with `just infra-up` or `docker compose --profile social-mocks up -d social-api-wiremock`.

Use `http://localhost:8089` from the host and `http://social-api-wiremock:8080` from containers on
the `profiletailors` network. Configure the Hub's base URLs in `apps/hub/.env`:

```dotenv
LINKEDIN_BASE_URL=http://localhost:8089
LINKEDIN_TOKEN_BASE_URL=http://localhost:8089
LINKEDIN_AUTHORIZATION_BASE_URL=http://localhost:8089
THREADS_API_BASE_URL=http://localhost:8089
THREADS_AUTHORIZATION_BASE_URL=http://localhost:8089
```

The mappings cover LinkedIn authorization, token exchange, user profile, post creation, image upload,
and selected error responses. Threads mappings cover authorization, token exchange, profile lookup,
container creation/status, publishing, and selected error responses. They provide deterministic
development responses; they do not emulate every provider behavior.

When a Hub container uses the Compose network, replace only the server-side API and token bases with
`social-api-wiremock:8080`. Keep the authorization bases at `http://localhost:8089`: the browser
follows those URLs from the host. The LinkedIn upload mappings build upload URLs from the request
origin so uploads stay on the same WireMock instance.

The publishing driver `simulated` is separate and makes no HTTP requests.
