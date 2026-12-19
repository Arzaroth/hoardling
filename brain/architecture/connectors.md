# Direct access

Hoardling targets a local Rust client with no browser, Woob, intermediary
or hosted backend. The current build has no network transport. The previous
WebKit experiment depended on a person navigating the bank website.

[Arkéa’s account information API](https://getarkea.com/fr/usecase/5ab94d4a-cf04-41c9-a710-07599b42546c/)
describes accredited provider access. A personal sign-in method has yet to
be established. The first live milestone requires native authentication with
the bank’s normal verification, then an account and history read.

## Sources

[Dependencies](../../Cargo.toml), [launcher](../../probe) and
[CLI](../../src/main.rs).
