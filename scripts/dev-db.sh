#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
COMPOSE_FILE="$ROOT/deploy/compose/docker-compose.dev.yml"
DB_HOST="127.0.0.1"
DB_PORT="5432"

port_open() {
  (exec 3<>"/dev/tcp/${DB_HOST}/${DB_PORT}") 2>/dev/null
}

wait_for_db() {
  local deadline=$((SECONDS + 45))
  until docker compose -f "$COMPOSE_FILE" exec -T postgres pg_isready -U nukar -d nukar >/dev/null 2>&1; do
    if ((SECONDS >= deadline)); then
      echo "dev Postgres did not become ready within 45s" >&2
      exit 1
    fi
    sleep 1
  done
  echo "dev Postgres is ready at ${DB_HOST}:${DB_PORT}"
}

up() {
  if port_open; then
    echo "dev Postgres is already reachable at ${DB_HOST}:${DB_PORT}"
    return
  fi
  echo "starting dev Postgres..."
  docker compose -f "$COMPOSE_FILE" up -d
  wait_for_db
}

reset() {
  echo "resetting dev Postgres (destroying volume)..."
  docker compose -f "$COMPOSE_FILE" down -v
  echo "starting dev Postgres..."
  docker compose -f "$COMPOSE_FILE" up -d
  wait_for_db
}

status() {
  docker compose -f "$COMPOSE_FILE" ps
  if port_open; then
    echo "port ${DB_PORT} is open"
  else
    echo "port ${DB_PORT} is closed"
  fi
}

case "${1:-up}" in
  up)
    up
    ;;
  reset)
    reset
    ;;
  status)
    status
    ;;
  *)
    echo "usage: $0 [up|reset|status]" >&2
    exit 1
    ;;
esac
