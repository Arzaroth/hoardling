# DEC-20261230-99c34e Repository icon

**Kind** Rule

**Status** active

**Who** The owner approved a vector rendition of the current app dragon for repository branding.

**When** 2026-12-30

**What** Keep the standalone SVG at the root and display it in the README. Render repository avatars from the same vector artwork. Keep Android’s adaptive launcher resources separate.

**Why** The original root icon was removed when the app artwork changed. A scalable repository icon keeps the branding consistent without depending on Android packaging.

**Where** `icon.svg`, `README.md`

**Tests** Render `icon.svg` at 512 pixels and compare it with the approved preview. Verify `README.md` loads the tracked icon.

**Evidence** The owner approved the side-by-side comparison with `app/assets/dragon.webp`.

**Revisit** When the app’s dragon changes.
