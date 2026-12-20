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

The [Exodus Privacy package report](https://reports.exodus-privacy.eu.org/en/reports/com.fortuneo.android/latest/)
consulted for version 15.0.2 (27706) lists the Android biometric and
fingerprint permissions. Its reported APK SHA-256 is
`594f3169f29f7da5cddee135080ff0dca7a56c470404edd793d4314acde61776`.
The link follows the latest report and can change. This is third-party
manifest evidence. No APK or IPA was available for direct REA inspection.

## Unknowns

These sources cannot establish whether the app resumes a session, starts
a new one or displays cached data after biometric unlock. They cannot
establish how authentication state is protected, its lifetime, or whether
an independent provider can use the same enrollment mechanism. No iOS
implementation has been inspected.

Keep local access to cached information separate from permission to fetch
new data. The existing provider uses the web session only. Mobile support
remains unverified.

## Sources

[Fortuneo provider](../../src/fortuneo/mod.rs),
[session storage](../../src/fortuneo/local.rs),
[session tests](../../src/fortuneo/tests.rs) and
[provider guide](providers.md).
