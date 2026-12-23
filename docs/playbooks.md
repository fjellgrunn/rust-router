# Fjell router for Rust playbooks

## Change the component

1. Register the entry route and allow only amountMinor and currency for an authorized account.
2. Deny the root and assert the reader never runs. Supply a malformed path and expect 400.
3. Add a private actor and populated merchant details. Verify both are absent from the response.
   Deny access to the merchant and confirm even its key disappears.
4. Mark the entry deleted. Expect the same externally visible result as a missing entry.
5. Return the wrong identity, a nested field or a missing requested field. Let a host map each
   contract error safely. Never forward a backend exception to the client.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
