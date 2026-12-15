# Deploy

One image runs every command of the binary: `serve` (HTTP), `worker` (jobs and events),
`migrate`, and module commands such as `user create-admin`.

## The image (`Dockerfile`)

| Stage | Does | Why |
|---|---|---|
| `chef` / `planner` | `cargo chef prepare` lists the dependencies | dependency builds are cached apart from our code |
| `builder` | `cargo chef cook`, then `cargo build --release --locked --bin app` | a code change rebuilds only our crate |
| runtime | `gcr.io/distroless/cc-debian12:nonroot` + the binary | ~40 MB, no shell, non-root, CA certs for TLS |

The image sets `HTTP__HOST=0.0.0.0`, `HTTP__PORT=8080`, `LOG__JSON=true`. Everything else comes
from the environment (`.env.example` lists every key). No secret is baked into the image.

## Running it

| Command | Does |
|---|---|
| `make docker-build` | build `rust-clean-arch:local` |
| `make up` | Postgres, then `migrate` (runs once, exits), then `app` on `127.0.0.1:8080` and `worker` |
| `make down` | stop all of it (the Postgres volume is kept) |

`make up` reads `JWT__SECRET` from `.env` or the shell. The app refuses to start without one of
32+ random bytes: `JWT__SECRET=$(openssl rand -base64 48)`.

## The first admin

Admins are made from the terminal, never over HTTP. The password is read from stdin, so it
doesn't show in `ps` or shell history:

```sh
printf '%s\n' "$ADMIN_PASSWORD" | docker compose -p rust-clean-arch --profile app run --rm -T app \
  user create-admin --email admin@example.com
```

Locally: `printf '%s\n' "$ADMIN_PASSWORD" | cargo run -- user create-admin --email admin@example.com`.

- Create the first admin **before** the app is reachable, or someone can register that email first.
- Pipe the password in. Typed at a terminal it is echoed.

## Rules

| Rule | Why |
|---|---|
| Run `serve` and `worker` as separate services; scale each on its own (several workers are safe: `SKIP LOCKED`) | a slow job never holds up a request |
| Migrations run as their own step (`app migrate`) before `serve`, never inside `serve` | several app replicas must not race to migrate |
| Config only from environment variables; no `.env` inside the image | the same image runs in every environment |
| Secrets come from the platform's secret store, never from the Dockerfile or compose file | images and repos leak |
| The runtime image has no shell or package manager | smaller attack surface |
| The container listens on `0.0.0.0`; only the host port mapping decides who can reach it | compose binds to `127.0.0.1` locally |
| CI builds the image on every PR (`.github/workflows/ci.yml`) | a broken Dockerfile fails before merge |

Rate limiting keys on the TCP peer IP. Behind a load balancer every client shares its IP, so
either limit at the load balancer or switch `http/middleware/rate_limit.rs` to a forwarded-header
key extractor, and only if the proxy overwrites that header (clients can forge it otherwise).

Health check: `GET /health` (200 when the database answers). The runtime image has no shell
or curl, so the orchestrator (load balancer, Kubernetes probe) calls it over HTTP.
