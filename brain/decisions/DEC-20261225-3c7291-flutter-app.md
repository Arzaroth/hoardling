# DEC-20261225-3c7291 Flutter app

**Kind** ADR

**Status** active

**Who** The maintainer chose Flutter with a Rust engine and approved the first build. The implementer chose the bridge, the demo data and the visual design.

**When** 2026-12-25

**What** Keep the app in `app/` and its C interface in the separate `bridge/` crate. Exchange JSON through one call function and one free function. Give each bank connection its own thread. Compile Rust from the Flutter build hook. Ship fictional accounts only and request no internet permission. Keep a failed refresh's previous reading on screen with its original time. Reconnect only when the user asks.

**Why** The core crate forbids unsafe code and its connections borrow their provider, so a thread that owns both fits without changing the engine. Building Rust in the hook lets Dart tests call the real library. Fictional accounts let the maintainer judge the interface before the app may handle credentials.

**Where** `bridge/Cargo.toml`, `bridge/src/lib.rs#hoardling_call`, `bridge/src/worker.rs#Worker`, `bridge/src/wire.rs#Reply`, `bridge/src/demo.rs#Demo`, `app/hook/build.dart`, `app/lib/**`, `app/assets/**`, `app/android/**`, `app/pubspec.yaml`, `app/pubspec.lock`, `app/analysis_options.yaml`, `app/.gitignore`, `app/.metadata`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.mise.toml`, `.repo/lint`, `.repo/test`, `mise-tasks/setup`, `mise-tasks/apk`, `brain/impact.json`

**Tests** `bridge/tests/bridge.rs` covers failure, reconnection and the C interface. `app/test/engine_test.dart` calls Rust from Dart. `app/test/app_test.dart` covers screen states, large text, contrast and reduced motion. `app/test/format_test.dart` covers money and dates. `app/test/flutter_test_config.dart` loads the shipped font.

**Evidence** The release APK ran on an Android 16 x86_64 emulator, where every demo state was exercised. Its manifest has no internet permission. No physical phone or iPhone has run it.

**Revisit** The offline restrictions apply to the demo. The [private reader](DEC-20261226-582d94-private-reader.md) uses a separate Android package and input channel. When a real provider needs prompts in the app, a Mac is available for iOS, or the application ID must become permanent.

**Alternatives** flutter_rust_bridge generates typed bindings and streams, at the cost of generated code and a pinned generator for five operations. Rewriting the reader in Dart would discard the tested engine.

**Consequences** Adding a field means editing both sides of the JSON. Providers that ask for input cannot connect through the bridge yet. Replies are ordinary strings, so credentials need a separate design before they cross it.
