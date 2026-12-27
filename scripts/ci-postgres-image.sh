#!/usr/bin/env bash
# Both official registries serve this exact multi-platform OCI index; see CONTRIBUTING.md.
readonly POSTGRES19_DIGEST='sha256:6b82e2d3451fb17269ec8993e3aaad8e02f8d729c8c207a0a3cb83a3e938b6b8'
readonly POSTGRES19_ECR="public.ecr.aws/docker/library/postgres:19-alpine@$POSTGRES19_DIGEST"
readonly POSTGRES19_HUB="docker.io/library/postgres:19-alpine@$POSTGRES19_DIGEST"

ci_postgres_image() {
  case "${PT_HUB_CI_POSTGRES_IMAGE:-}" in
    "$POSTGRES19_ECR"|"$POSTGRES19_HUB") printf '%s\n' "$PT_HUB_CI_POSTGRES_IMAGE" ;;
    *) printf 'CI requires the exact pinned PostgreSQL image selected by the pre-pull step.\n' >&2; return 64 ;;
  esac
}

# Preserve local pull-if-missing behavior; CI must consume the already-pulled immutable reference.
postgres_test_image() {
  if [[ "${GITHUB_ACTIONS:-false}" == true ]]; then
    ci_postgres_image
  else
    printf '%s\n' "$POSTGRES19_ECR"
  fi
}

postgres_test_pull_policy() {
  if [[ "${GITHUB_ACTIONS:-false}" == true ]]; then
    printf 'never\n'
  else
    printf 'missing\n'
  fi
}
