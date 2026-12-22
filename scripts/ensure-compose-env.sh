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
fi

mkdir -p "$project_root/tmp/logs"
chmod 0755 "$project_root/tmp/logs"

has_local_value() {
    check_key=$1
    check_placeholder=$2

    awk -F= -v key="$check_key" -v placeholder="$check_placeholder" '
    {
        normalized_key = $1
        gsub(/^[[:space:]]+|[[:space:]]+$/, "", normalized_key)
        if (normalized_key == key) {
            value = substr($0, index($0, "=") + 1)
            gsub(/^[[:space:]]+|[[:space:]]+$/, "", value)
            if (value != "" && value != "\"\"" && value != "\047\047" && value != placeholder) configured = 1
        }
    }
    END { exit !configured }
' "$env_file"
}

set_local_value() {
    key=$1
    value=$2
    placeholder=${3:-}

    if has_local_value "$key" "$placeholder"; then
        return 0
    fi

    temp_file=$(mktemp "$env_file.XXXXXX")
    trap 'rm -f "$temp_file"' EXIT HUP INT TERM
    awk -v key="$key" -v value="$value" '
        BEGIN { pattern = "^[[:space:]]*" key "[[:space:]]*=" }
        $0 ~ pattern {
            if (!replaced) {
                print key "=" value
                replaced = 1
            }
            next
        }
        { print }
        END {
            if (!replaced) print key "=" value
        }
    ' "$env_file" > "$temp_file"
    mv "$temp_file" "$env_file"
    trap - EXIT HUP INT TERM
}

set_local_value POSTGRES_PASSWORD "$default_password"
if ! has_local_value GRAFANA_ADMIN_PASSWORD admin; then
    grafana_password=$(openssl rand -hex 24)
    set_local_value GRAFANA_ADMIN_PASSWORD "$grafana_password" admin
fi