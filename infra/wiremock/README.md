# Social API WireMock

Start the `social-mocks` profile with `just infra-up` or `docker compose --profile social-mocks up -d social-api-wiremock`.

Use `http://localhost:8089` from the host and `http://social-api-wiremock:8080` from containers on
the `profiletailors` network. Configure the Hub's base URLs in `apps/hub/.env`:

```dotenv
LINKEDIN_BASE_URL=http://localhost:8089
LINKEDIN_TOKEN_BASE_URL=http://localhost:8089
THREADS_API_BASE_URL=http://localhost:8089
```

The mappings cover LinkedIn authorization, token exchange, user profile, post creation, image upload,
and selected error responses. Threads mappings cover authorization, token exchange, profile lookup,
container creation/status, publishing, and selected error responses. They provide deterministic
development responses; they do not emulate every provider behavior.

When a Hub container uses the Compose network, replace each `localhost:8089` base with
`social-api-wiremock:8080`. The LinkedIn image-upload mapping builds its upload URL from the request
origin so the binary upload stays on the same WireMock instance.

The publishing driver `simulated` is separate and makes no HTTP requests.
