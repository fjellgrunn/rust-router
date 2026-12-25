# Using fjell-router 0.1.0-alpha.1 with an agent

A route joins authenticated scope, path parameters and a client body. Decide which values are authoritative before invoking a reader or writer.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Endpoint`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Configure a reader and request-specific policy. Exercise get with a denied parent and an allowed record with a hidden reference. Confirm the policy runs before the denied lookup.

**Skip it when appropriate.** An existing handler with equivalent typed parsing and policy enforcement needs no second routing layer.

**First test.** Send a body naming B/0 to the route for A/0. Observe a rejection and zero calls to the writer. Repeat without permission.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell router for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Keep policy enforcement before lookup and apply it again to each reference.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
