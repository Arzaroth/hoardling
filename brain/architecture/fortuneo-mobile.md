# Fortuneo mobile evidence

## Enrollment and access

Fortuneo describes an initial sign-in, email confirmation to associate a
phone and SMS verification in its [mobile enrollment guide](https://www.fortuneo.fr/faq/je-viens-d-ouvrir-un-compte-comment-me-connecter-a-mon-acces-client).
Its [terms, sections 12.1 to 12.3](https://www.fortuneo.fr/datas/files/fortuneo_cg.pdf#page=6)
describe a security cookie for device recognition, biometric data
remaining on the phone and the possibility of a password challenge.
A recognized device and a currently authorized banking session are
distinct facts.

## Package evidence

The [Play listing](https://play.google.com/store/apps/details?id=com.fortuneo.android)
and [Fortuneo's Android App Links declaration](https://mabanque.fortuneo.fr/.well-known/assetlinks.json)
identify the production package as `com.fortuneo.android`. The declaration
also supplies a signing certificate fingerprint for checking an APK.
The [Apple association file](https://mabanque.fortuneo.fr/.well-known/apple-app-site-association)
identifies the production iOS bundle as `com.fortuneo.fortuneo`.
These files describe links handled by the apps, without explaining
their authentication logic.

On 2026-12-20, a fresh Android 16 emulator downloaded Fortuneo 17.0.1
(28742) from Google Play through [Aurora Store](https://f-droid.org/packages/com.aurora.store/)
in anonymous mode. Android installed a base APK and the x86_64 and
xxhdpi splits. For each file, Android SDK `apksigner` verified the
signature and the signer matched Fortuneo's App Links declaration.
The base APK SHA-256 was
`cdd22e8576417d98799a5aabf262c6f645399f31441401a6f9e8f354484fc687`.
The APKs and analysis output stay outside the repository. The banking
app was never launched.

## What the Android build shows

REA with JADX found separate `BiometryLoginCommand` and
`ClassicLoginCommand` destinations. The former names a
`BiometryLoginFragment`. Android SDK resource and DEX inspection
connects the screens to the following behavior.

- **Device association.** The enrollment copy describes linking the phone
  to the customer through email. Separate prompts cover enabling biometric
  sign-in and confirming a change to the phone's registered biometrics
  with a password (`fingerprint_database_changed`).
- **Session expiry.** The same UI class references both
  `fingerprint_scan_proposal_expire` and `disconnected_auto_message`.
  One asks for a fingerprint after expiry, the other for a password.
  A user who only sees a fingerprint prompt may already have timed out.
- **Inactivity.** The settings code references the inactivity duration
  and the 1, 2 and 10 minute labels. A separate setting describes signing
  out when the app enters the background. These are app controls. The
  default selection and the server's session lifetime remain unknown.
- **Demo.** The app contains a demo dialog, describes fictional account
  data and has messages for unavailable or unimplemented actions.
  Its presence is evidence of a possible way to study screens without
  a bank account. Availability on this emulator was never tested.

## What phone enrollment establishes

On 2026-12-26, static inspection of build 28742 found three separate
parts of phone enrollment.

- **Customer confirmation.** The app describes a trusted phone linked to
  the customer identifier. The email link lasts 30 minutes from the
  request (`enrollment_mail_secure_2`). The error screen covers both
  expiry and use on the wrong device. A separate SMS code confirms the
  phone number. The 30 minutes apply only to the email link.
- **Link handling.** The Android manifest requests automatic verification
  for HTTPS enrollment links on [www.fortuneo.fr](https://www.fortuneo.fr/.well-known/assetlinks.json)
  and [mabanque.fortuneo.fr](https://mabanque.fortuneo.fr/.well-known/assetlinks.json).
  Both domains list the official package and signing certificate.
  Neither lists Hoardling. [Android App Links](https://developer.android.com/training/app-links/about)
  use this association to route links. This establishes neither the URL
  delivered by a particular email nor the checks made by the bank's server.
- **Device credentials.** Arkéa's `EnrollmentService` distinguishes
  `NOT_ENROLL_ON_SERVER`, `SEED_DEVICE_NOT_FOUND_ON_DEVICE` and `VALID`.
  It also references the `PUBLIC_KEY_VALIDATION` and
  `DEVICE_SEED_VALIDATION` steps. This supports a bank registration
  paired with local credential material. The code allows different
  states and does not establish a fixed sequence for every customer.

The app has separate errors for Keystore failures and too
many associated devices. It warns that three incorrect security codes
can block account access (`enrollment_failed_wrong_pass_title`).
No enrollment, code submission or device removal was attempted.

## When the app asks for enrollment again

The normal sign-in path in build 28742 distinguishes a phone with no
bank registration from a registered phone missing its local credential.
**The second case can change bank state.** The app requests revocation
of a device credential as part of recovery. No live request was made.
The APK alone cannot tell us whether Fortuneo would match an independent
installation to an existing registration, or which device would be affected.

The app checks the strong security flag in the customer's access information
before looking up enrollment. A failed lookup and a successful response
without that flag have different outcomes.

| Observed input | Result in the official Android app |
| --- | --- |
| Access information fails, or the enrollment lookup reports an error | The coordinator marks the user disconnected. |
| Strong security is absent or false on a successful response | The app takes a separate path without the usual device lookup. Biometric sign-in can fall back to a password here. |
| Bank reports no enrollment | Start enrollment. This branch makes no revocation request. |
| Bank reports enrollment, local credential absent | Request revocation and select the start of enrollment. The app does not wait for confirmation of revocation in this callback. |
| Bank reports enrollment, local credential present | Finish the enrollment check. The coordinator can still check for account migration before continuing. |
| Customer cancels enrollment | Emit a cancellation state and then mark the user disconnected. |

On the normal start path, password sign-in obtains the next enrollment
step. The UI distinguishes email from SMS confirmation. Biometric sign-in
instead reports that a dialog is needed. The coordinator checks the sign-in
method again and returns a password requirement for the biometric case.
An incoming enrollment link has a separate route back to the enrollment
screen after session setup. The presence of that route says nothing about
whether an independent app can initiate a session.

### Offline verification

The analysis matched enum assignments to the actual DEX switch targets
in the [verified APK](#package-evidence). These build-specific names
identify the observations for rechecking after an update.

- `ve8.invokeSuspend` checks `InfosAccessResponse.getStrongSecurity`.
  The Arkéa status callback reads `isEnrolled`. The app maps the three
  results through `ue8` and `re8.a`. Only the missing-credential branch
  invokes `DeviceService.revokeSeed`, which dispatches a network request.
- `us6` and `eg.invokeSuspend` map the enrollment and authentication
  states to the UI flow. `ez0` and `yy0.emit` consume its results.
  `rz0.G` and `rz0.K` read the same sign-in mode flag. The latter can
  raise `PasswordRequiredException` before the enrollment screen opens.
- Static checks read the switch tables from the APK and compared them
  with the Android SDK disassembly. They cover control flow only. No
  bank code was executed. Hoardling's [web provider](connectors.md)
  has no device enrollment or revocation action.

## Can another Android app use the enrollment?

**Shared enrollment is disabled in this build.** The Arkéa library
contains code for sharing enrollment between apps. The Fortuneo build
configures no peers. Three observations from build 28742 support this.

1. The resource `anrlib_enrollment_shared_permission` is empty and
   `anrlib_enrollment_shared_packages` has zero entries. Neither installed
   split overrides them.
2. The package lookup used by Arkéa's `UserService` returns the empty
   list when the permission string is empty. The check precedes package
   enumeration. This is an active check in the code that reads local
   enrollment state.
3. The library includes a `UserContentProvider` class. None of the three
   manifests declares that provider. [Android requires a manifest declaration](https://developer.android.com/guide/topics/manifest/provider-element)
   before it will run a content provider.

**Third-party consent is a separate flow.** The app's `App2AppResultType`
has both `TPP_INFO` and `NOT_RECOGNIZED` branches. The first presents
the provider's commercial name and asks the customer to approve account
access. The second says Fortuneo does not recognize the app as a trusted
partner. Both outcomes have call sites outside the enum and corresponding
UI resources (`app2app_tpp_info` and `app2app_application_not_recognized_info`).
This is a way to ask Fortuneo to authorize another provider. It gives
no evidence of the provider receiving the phone's enrollment.

## Can Hoardling enroll under its own name?

The Android flow starts with a customer who has already signed in.
It associates a device with that customer. The missing step for
Hoardling is how an independently built app can establish a mobile
session that Fortuneo accepts for association.

Static inspection of build 28742 on 2026-12-26 traced three inputs.

| Input | Where it comes from | What it establishes |
| --- | --- | --- |
| Customer access | The enrollment screen calls `requestFullWebEnrollment`. Both overloads and `getEnrollmentState` check for a nonempty access code from `SecuritySession`. | Even the method with “Web” in its name expects existing access. There is no evidence that the probe's web session qualifies. |
| SDK client ID | The value passed to `SecurityContext.setClientId` during Fortuneo's SDK initialization comes from `getCodeAcces` on the customer access record. | This field cannot serve as evidence of OAuth registration for an independent application. |
| Application identity | The HTTP library receives an application name from an Android string resource. A separate SDK utility reads Android package information. | These are local inputs. They do not reveal which checks the bank performs or whether it accepts another package. |

Arkéa's library can process a server-supplied list of allowed enrollment
methods. The DEX call inventory showed no direct call to
`getAllowedEnrollments`. Its presence alone cannot establish that the
Fortuneo screen offers those choices.

A separate check looked for [OAuth dynamic client registration](https://www.rfc-editor.org/rfc/rfc7591.html).
None of the four DEX files, compiled resource table or bundled JSON,
XML, text and properties assets contained the literal names
`registration_endpoint`, `registration_client_uri` or `client_id_issued_at`.
This limited check cannot exclude obfuscated code, downloaded configuration
or registration outside the app. The [public developer catalogue](https://getarkea.com/fr/products/)
describes provider products. The reviewed sources give no way to provision a
personal Android client for this flow.

## What follows a biometric check

On 2026-12-26 the base APK hash and signing certificate were verified
again. Android SDK DEX inspection of build 28742 went beyond the earlier
navigation and resource analysis. The observations below concern code
paths, with no customer session or network trace.

- **Activation.** The app constructs an `ActivateBiometryRequest` with
  `StrongSecurityData`. The biometric setup flow handles a `BiometryToken`
  with separate token, refresh token and hashed customer reference fields.
- **Later sign-in.** The result handler for `BiometryLoginFragment` has
  separate branches for changed credentials, failure and success. On one
  success path the app reads the saved refresh token and hashed reference.
  The two reads correspond to the same fields written by the session
  code. Missing values lead to `PasswordRequiredException`.
- **Bank session.** With those inputs the app can request authorization,
  process a returned secure token and enter the shared single sign-on
  and Arkéa `SecurityContext.startSession` path. The shared session code
  also checks for a nonempty refresh token before updating local state.

This supports a fresh sign-in using retained authorization after a local
biometric check. It does not show a month-long active session. Android's
[Keystore](https://developer.android.com/privacy-and-security/keystore)
can restrict a key to one app. The same phone and fingerprint do not give
Hoardling access to another app's private keys. The exact binding and
protection of Fortuneo's retained authorization are unverified.

### Password frequency

The inspected login paths contain password requirements for missing
saved authorization, certain unsuccessful authorization responses and
renewed enrollment. Any of these can interrupt access independently of
how old a token is. The day calculation in the same login coordinator
feeds a customer profile dialog. The SDK also compares users' last
connection dates. Neither observation establishes a biometric password
interval. No fixed 30-day rule was identified in the inspected paths.
Server policy and other code paths remain unknown.

## Assessment for Hoardling

Fortuneo's [mobile terms](https://www.fortuneo.fr/mentions-legales-avertissement-legal)
describe biometric sign-in for its own application and reserve the option
to require a password again. Its [strong authentication guide](https://www.fortuneo.fr/securite/proteger-operations-et-donnees/double-securite)
says the bank requests strong authentication at least every 90 days on
sign-in. That frequency gives no guaranteed session lifetime. The separate
[third-party account access terms, articles 8 and 8.1](https://mabanque.fortuneo.fr/datas/files/fortuneo_cg.pdf#page=20)
describe registered or approved providers and a 90-day account information
authorization. The [terms dated 18 January 2027](https://www.fortuneo.fr/files/fortuneo-cg-18012027.pdf#page=23)
retain that period. It says nothing about the lifetime of a biometric
refresh token or the frequency of additional password challenges.

Arkéa's [security flow matrix](https://getarkea.com/fr/psd2/compliance/)
lists web and app-to-app redirects as available for Fortuneo. It marks
embedded and decoupled authentication as unplanned.
Its [account information API](https://getarkea.com/fr/products/fff2413f-df66-42ac-9ae8-c104c60c25b8/)
offers balances and transactions with customer consent and strong
authentication. Arkéa describes this service for [approved aggregators](https://getarkea.com/fr/usecase/5ab94d4a-cf04-41c9-a710-07599b42546c/).
The advertised sandbox gives no evidence that a personal app can obtain
production access or enroll as a trusted phone.

The question for [Arkéa developer support](https://getarkea.com/fr/support/)
is specific to a personal app. The following draft has not been sent.

> Je développe une application Android personnelle pour consulter uniquement
> le solde et les opérations de mes propres comptes Fortuneo, sans serveur
> ni agrégateur. Puis-je enregistrer cette application avec son propre nom
> de paquet et son propre certificat de signature, puis associer mon
> téléphone à mon compte depuis cette application ? Si oui, existe-t-il
> une procédure de test avec des données fictives et une procédure de mise
> en service pour un particulier ? Après expiration de la session, quelles
> sont les conditions de renouvellement par biométrie et dans quels cas
> faut-il ressaisir le mot de passe ?

The reviewed sources give no procedure for enrolling Hoardling as an
independent biometric client. Keep web sign-in explicit. On expiry the
[engine](read-engine.md) stops requests and lets the caller distinguish
the last successful reading from a new bank read. Hoardling implements
no Fortuneo device enrollment or biometric authorization.
Its [Android lock](flutter-app.md) protects
the demo and the separate private website reader locally. The [monthly password limit](../decisions/DEC-20261226-6c5bd6-biometric-access.md)
remains unverified for fresh reads. Revisit this finding if Fortuneo
documents an independent enrollment path.

## Unknowns

Static inspection cannot establish which path the server accepts for a
specific phone, token lifetime or rotation, whether a new session replaces
an old one, or whether an independent client can enroll. No iOS
implementation has been inspected.

Keep local access to cached information separate from permission to fetch
new data. The [Android reader](../decisions/DEC-20261227-33323a-fortuneo-foreground-session.md)
keeps the web session in memory across locks until the bank refuses it,
the app drops it or the process ends. The five-minute reuse limit still
applies to the Linux probe's keyring slot.

## Sources

[Fortuneo provider](../../src/fortuneo/mod.rs),
[session storage](../../src/fortuneo/local.rs),
[session tests](../../src/fortuneo/tests.rs) and
[provider guide](providers.md).
