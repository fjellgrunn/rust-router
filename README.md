# Fjell router for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

An authorization-aware GET endpoint with explicit projections for Fjell Items.

Connect a Route, a scoped reader and a permission function. Select the fields and named
references a caller can see. The result includes the full key and managed event times.
Reference keys have an independent access check. Missing, denied and deleted records share
one 404 response. Malformed paths return 400. The host owns authentication, safe exception
mapping and network transport. This preview exposes no mutation routes.

## Try this checkout

```sh
cargo test --locked --all-features
```

Use `Endpoint::new(route, reader, can_read, &["amountMinor", "currency"], &[])?`.
Forward the resulting status, body and `Response::HEADERS` from the host.

## Component boundary

- Cargo crate `fjell-router` exposes `fjell_router`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation) · [logging](https://github.com/fjellgrunn/rust-logging) · [http-api](https://github.com/fjellgrunn/rust-http-api)
- The [component guide](https://getfjell.com/express-router.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-express-router)
