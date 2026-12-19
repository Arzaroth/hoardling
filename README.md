# Hoardling

<img src="icon.svg" width="220" alt="A sleeping dragon guarding its coins">

Can a personal client read a Fortuneo current account and a Caisse d’Épargne
Livret A directly? This Linux terminal prototype checks one institution at a
time. No aggregator, account database or Hoardling server is involved.

**Status** · The pinned connectors load and the tests pass with synthetic inputs.
Live sign-in, reliable refresh and phone packaging remain unverified. No licence
has been chosen. Keep the project private.

## Before a live run

The local open-source [Woob](https://woob.tech/modules) connector receives
your ID, password and any requested sign-in code. It can access more than
Hoardling's two read operations. This is an unofficial client. Only continue
if your bank permits this access and you trust the installed code and the
machine. You can inspect [the launcher](probe), [session](hoardling/terminal.py)
and [archive verification](hoardling/connectors.py) first.

Use a private, unrecorded Linux terminal. Keep all personal input out of chat,
command arguments, environment variables, screenshots and shared logs.
A bank may send a sign-in prompt, record access or lock an account after
failed attempts. Reject anything unexpected, especially a payment or recipient
approval. After a rejection, check the bank's own site before trying again.

## Run

A configured checkout only needs the last command for the chosen bank.
For a fresh checkout install mise, curl, gpgv and GNU coreutils, review the
project files and run the following from the root.

```sh
mise trust
mise install
mise run setup
./probe --help
```

Setup downloads dependencies and the [pinned Woob archives](archives.sha256).
It verifies hashes and signatures before a session. If an archive changes,
stop and review the new release. The original signing key was retrieved from
the same Woob host as the archives.

Choose one command. Both make live requests after the hidden credentials
are entered. Use Ctrl+C to cancel. Leave out `--verify-balance` to skip
the optional private comparison with the bank's displayed balance.

```sh
./probe --live fortuneo --verify-balance
./probe --live caissedepargne --verify-balance
```

The account list may include other products. Hoardling requests history only
for a unique match. For the balance check enter an amount such as `1234,56`,
without a currency sign or thousands separator. Select `y` to repeat the read.
The comparison prompt compares the amount locally and never prints it.

| Exit | Meaning |
| --- | --- |
| 0 | Same account, EUR balance and nonempty history across two reads |
| 1 | Cancelled, inconclusive, changed data or connector failure |
| 2 | Invalid arguments or no private interactive terminal |

Agreement cannot establish freshness, completeness or session reuse after
restart. Each run starts from scratch. No transfer, recipient management
or virtual card command is provided. See [the field guide](brain/features/session.md).

## Development

```sh
mise run check
.repo/test
mise run audit
```

The tests use synthetic data. On Linux with unprivileged user namespaces,
`unshare -rn .repo/test` also blocks outside networking. The coverage floor
is 98% of application lines. Run the audit on clean, committed history.

[Roadmap](ROADMAP.md) · [Technical index](brain/BRAIN.md) · [Open items](TODO.md)
