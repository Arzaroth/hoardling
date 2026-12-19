# Fortuneo access

The Rust binary embeds WebKitGTK in a temporary browser context. The launcher
uses Cargo offline after setup. No connector modules are loaded. The desktop
feature supplies GTK and WebKit. The parser builds without either dependency.

A live run opens the [customer site](https://mabanque.fortuneo.fr/mon-espace).
Hoardling checks navigation and the top-level page origin before reading.
This check does not filter every resource requested by the site. The bank
controls the form, authentication and any approval prompts. The embedded
browser is part of the trusted application. It has a normal web session,
including any actions the site makes available.

On each explicit read, an isolated script checks the origin again and rejects
pages with password or one-time-code inputs. It returns rendered body text,
capped at one million characters. This can include unrelated personal details.
The app reads no form values or cookies and writes no account files. It
keeps the first parsed snapshot in process memory until the window closes.

## Sources

[Launcher](../../probe), [browser](../../src/main.rs),
[parser](../../src/lib.rs) and [build](../../Cargo.toml).
