-- Run as the migration owner, after successful migrations and before any serving process.
REVOKE ALL ON public.migrations FROM pt_runtime;
REVOKE ALL ON SEQUENCE public.migrations_id_seq FROM pt_runtime;

-- Keep redirect's rate-limit state separate from any Hub cache or session state.
CREATE SCHEMA IF NOT EXISTS redirect_state AUTHORIZATION pt_migrator;
CREATE TABLE IF NOT EXISTS redirect_state.cache (LIKE public.cache INCLUDING ALL);
CREATE TABLE IF NOT EXISTS redirect_state.cache_locks (LIKE public.cache_locks INCLUDING ALL);
GRANT USAGE ON SCHEMA redirect_state TO pt_redirect;
GRANT SELECT, INSERT, UPDATE, DELETE ON redirect_state.cache, redirect_state.cache_locks TO pt_redirect;

-- Only the columns used by links-core's two redirect queries; the service cannot edit the destination.
GRANT SELECT (id, archived_at) ON public.workspaces TO pt_redirect;
GRANT SELECT (workspace_id, slug, archived, expires_at, clicks, destination), UPDATE (clicks)
    ON public.short_links TO pt_redirect;
GRANT SELECT (workspace_id, domain_name, status) ON public.link_domains TO pt_redirect;
