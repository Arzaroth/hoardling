<p align="center">
  <img src="icon.svg" width="128" alt="A dragon guarding a gold coin">
</p>

# Hoardling

Hoardling is an independent Android app for Fortuneo. Unlock with biometrics
to see your last balance and activity, even offline. Pull down to refresh
directly from Fortuneo. The app uses Fortuneo’s customer website and runs
without a Hoardling server or an account aggregator.

**Experimental.** Fortuneo is the only supported bank. Website changes can
interrupt sign-in or make a feature unavailable. Keep the official app
available for approvals and recovery.

> [!WARNING]
> Hoardling can send real payment instructions and change bank settings.
> These actions have only been tested with synthetic responses. Check the
> recipient, amount and date in both apps. If a submission times out or the
> result is unclear, check the original order in Fortuneo before retrying.
> Approval alone does not confirm delivery.

## What you can do

- **Accounts and activity**. Switch between accounts, search transactions
  and see upcoming payments in **Forecast**. Use **More → Search bank
  history** for a longer date range on a current account.
- **Transfers**. Review limits and send money between eligible accounts
  or to a beneficiary. Fortuneo determines which standard, instant,
  scheduled and recurring options are available.
- **Beneficiaries and cards**. Check a recipient’s name, edit labels,
  review card limits, change supported settings and manage virtual cards.
- **Documents and messages**. Download statements, export history and
  exchange messages with Fortuneo. Downloads and attachments saved outside
  the app are outside its biometric lock.

See [supported operations and known gaps](brain/features/native-actions.md)
for individual restrictions, including when to use Fortuneo to change or
cancel an order.

## Build for Android

Use Linux with Git, [mise](https://mise.jdx.dev), rustup, Python 3 and a C
toolchain. Install the Android SDK and NDK 28.2, set `ANDROID_HOME` to the SDK
directory and put `platform-tools` on your path. The default build targets
ARM64 phones running Android 9 or later with strong biometrics enrolled.

```sh
git clone https://github.com/Arzaroth/hoardling.git
cd hoardling
mise trust
mise install
mise run setup
mise run apk
adb install -r app/build/app/outputs/flutter-apk/app-personal-release.apk
```

The personal build uses your local debug signing key. Keep the APK and key
private. The package name is `dev.marcdown.hoardling`.

## First sign-in

1. Open **Hoardling Private** and choose **Protect with biometrics**.
   This sets up encrypted storage on the phone.
2. Select **Fortuneo** and sign in with your website credentials. You can
   switch to a password manager for up to 30 seconds with the screen on.
3. If prompted, choose how to fill the code before tapping **Request one
   SMS**. Check the message is for this sign-in, then tap **Verify sign-in**.
   Never use a sign-in code to approve a transaction.
4. Compare the balance and timestamp with Fortuneo before relying on them.

### Filling the six digits

By default, type, paste or use a keyboard suggestion. **Fill from SMS** asks
Google to share one message for this request only.

To skip repeated prompts, choose **Autofill future sign-ins** and grant
Android SMS access. This permission covers all incoming texts. Hoardling
listens only while you wait for a sign-in code, for up to two minutes.
It stops when you leave the app or start typing. It never reads your inbox.
Payment approval codes stay manual.

If Android or the installer blocks access, or a message goes unrecognized,
enter the code yourself. Uncheck the option at the next sign-in to stop
listening, or revoke the SMS permission in Android Settings.

### Sessions and saved balances

The app keeps the bank session in memory. Fortuneo decides when it expires.
An estimated end time can appear on screen. Refresh still works while the
bank accepts the session.

**Sign out** ends local session reuse. The last successful reading stays
encrypted on the phone, without your login, password, SMS code or session.
Choose **Delete saved data** on the lock screen to remove it before
changing users.

## Development

Flutter renders the [Android interface](brain/architecture/flutter-app.md).
A [Rust library](brain/architecture/read-engine.md) handles bank sessions
and reads. The [provider guide](brain/architecture/providers.md) explains
how to add another bank.

After setup, run the Linux checks with synthetic data. Rust and Flutter
each require at least 98% line coverage.

```sh
cargo install cargo-llvm-cov --version 0.9.1 --locked
mise run check
mise x -- .repo/test
mise run audit
```

Keep bank captures, account details, SMS codes and credentials out of
issues, commits and test fixtures. Licensing and distribution remain open.

[Roadmap](ROADMAP.md) · [Architecture and decisions](brain/BRAIN.md) · [Changelog](CHANGELOG.md)
