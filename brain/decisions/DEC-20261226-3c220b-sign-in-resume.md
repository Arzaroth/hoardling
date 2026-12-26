# DEC-20261226-3c220b Sign-in resume

**Kind** ADR

**Status** active

**Who** The maintainer requested the MarcDown application ID and a working password manager round trip. The implementer chose the demo suffix and the in-memory resume behavior.

**When** 2026-12-26

**What** Install the private build as dev.marcdown.hoardling. Give the offline demo the .demo suffix. Treat them as fresh installations with separate data.

**Why** Android and password managers distinguish installations by package. The private reader is the main app.

**Where** `app/android/app/build.gradle.kts`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/MainActivity.kt#MainActivity`, `app/android/app/src/main/kotlin/dev/marcdown/hoardling/SnapshotStore.kt#SnapshotStore`

**Tests** Check both release manifests built with `mise-tasks/apk` for the expected package, launch activity and internet permission.

**Evidence** The maintainer reported that opening a password manager cancelled sign-in on the private build.

**Revisit** Before distribution or changes to sign-in lifetime or device protection.

**Alternatives** Keeping the private suffix would give the main app a different ID from the one requested.

**Consequences** Android cannot upgrade the former package in place. Enroll the new app separately.
