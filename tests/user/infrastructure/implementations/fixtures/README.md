# PostgreSQL user repository tests

Use a fresh, disposable PostgreSQL container and apply the checked-in migrations in order. The tests require the dedicated database and role `fuf_user_repository_test`, a loopback connection, and synthetic records. Each test rolls back its writes.

From the repository root, with `postgres:17-alpine` already available locally:

```sh
(
set -eu
password=$(openssl rand -hex 16)
container=$(docker run --pull never --rm -d -p 127.0.0.1::5432 \
  -e POSTGRES_USER=fuf_user_repository_test \
  -e POSTGRES_DB=fuf_user_repository_test \
  -e POSTGRES_PASSWORD="$password" postgres:17-alpine)
trap 'docker stop "$container" >/dev/null' EXIT
for i in $(seq 1 30); do
  if docker exec "$container" pg_isready -h 127.0.0.1 -U fuf_user_repository_test >/dev/null; then
    break
  fi
  sleep 1
done
for migration in migrations/*.sql; do
  docker exec -i "$container" psql --single-transaction -v ON_ERROR_STOP=1 \
    -U fuf_user_repository_test -d fuf_user_repository_test -f - < "$migration"
done
port=$(docker port "$container" 5432/tcp | cut -d: -f2)
FUF_USER_TEST_DATABASE_URL="postgresql://fuf_user_repository_test:$password@127.0.0.1:$port/fuf_user_repository_test" \
  cargo test --locked --features postgres-integration --test postgres_user_repository
)
```
