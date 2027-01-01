-- PostgreSQL's native initdb hook runs this once on a fresh dedicated volume.
-- Passwords come from Compose's required environment; never put them in Git.
\getenv migrator_password PT_PILOT_MIGRATOR_DB_PASSWORD
\getenv runtime_password PT_PILOT_RUNTIME_DB_PASSWORD
\getenv redirect_password PT_PILOT_REDIRECT_DB_PASSWORD
BEGIN;
CREATE ROLE pt_migrator LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'migrator_password';
CREATE ROLE pt_runtime LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'runtime_password';
CREATE ROLE pt_redirect LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'redirect_password';
ALTER DATABASE profiletailors OWNER TO pt_migrator;
REVOKE ALL ON DATABASE profiletailors FROM PUBLIC;
GRANT CONNECT ON DATABASE profiletailors TO pt_runtime, pt_redirect;
REVOKE CONNECT ON DATABASE postgres, template1 FROM PUBLIC;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO pt_runtime, pt_redirect;
ALTER DEFAULT PRIVILEGES FOR ROLE pt_migrator IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO pt_runtime;
ALTER DEFAULT PRIVILEGES FOR ROLE pt_migrator IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO pt_runtime;
COMMIT;
