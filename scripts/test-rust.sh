#!/bin/sh
# Refuse to use the development connection when the disposable fixture was not supplied.
set -eu
case "${TEST_DATABASE_URL-}" in
    postgres://?*|postgresql://?*) ;;
    *)
        printf '%s\n' 'Set TEST_DATABASE_URL to a disposable PostgreSQL database before running Rust tests.' >&2
        exit 2
        ;;
esac
if [ "$#" -eq 0 ]; then
    printf '%s\n' 'Pass a Cargo test command to scripts/test-rust.sh.' >&2
    exit 2
fi
export DATABASE_URL="$TEST_DATABASE_URL"
exec "$@"
