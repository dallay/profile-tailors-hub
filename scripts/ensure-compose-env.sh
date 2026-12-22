#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
env_file=${1:-"$project_root/.env"}
example_file="$project_root/infra/.env.example"
default_password=$(sed -n 's/^POSTGRES_PASSWORD=//p' "$example_file" | head -n 1)

if [ -z "$default_password" ]; then
    printf 'infra/.env.example must define a local POSTGRES_PASSWORD\n' >&2
    exit 1
fi

if [ ! -f "$env_file" ]; then
    (umask 077 && cp "$example_file" "$env_file")
    exit 0
fi

if awk -F= '
    $1 == "POSTGRES_PASSWORD" {
        value = substr($0, index($0, "=") + 1)
        gsub(/^[[:space:]]+|[[:space:]]+$/, "", value)
        if (value != "" && value != "\"\"" && value != "\047\047") configured = 1
    }
    END { exit !configured }
' "$env_file"; then
    exit 0
fi

temp_file=$(mktemp "$env_file.XXXXXX")
trap 'rm -f "$temp_file"' EXIT HUP INT TERM
awk -v password="$default_password" '
    BEGIN { replaced = 0 }
    /^POSTGRES_PASSWORD=/ {
        if (!replaced) {
            print "POSTGRES_PASSWORD=" password
            replaced = 1
        }
        next
    }
    { print }
    END {
        if (!replaced) print "POSTGRES_PASSWORD=" password
    }
' "$env_file" > "$temp_file"
mv "$temp_file" "$env_file"
trap - EXIT HUP INT TERM