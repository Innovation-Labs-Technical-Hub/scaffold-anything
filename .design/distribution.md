# Distribution

How the `scaffold` binary reaches users. This page is the whole design; most of
it is the last roadmap phase.

## What exists

`.github/workflows/release.yml` makes a prerelease for testers when a person
pushes a tag `v<version>`, with the gate of
[decision 0030](decisions/0030-release-from-proven-commit.md): CI has to pass in
full, and the checks of the apps only for those the tool offers. It has the six
archives below, a CycloneDX bill of materials for each, `SHA256SUMS` and a
build provenance attestation for every file.
The Linux binaries are linked against musl and the Windows ones against their C
runtime, so neither needs a library on the machine. macOS has two binaries. Each
archive holds the licenses of the libraries linked into the command and the
notices of the Rust standard library of the toolchain that built it
(`RUST_STANDARD_LIBRARY.html` and `..._LICENSES.txt`, taken from that
toolchain). The Linux archives also hold the notice of musl and the license of
LLVM's libunwind, kept in `xtask/notices/` for the pinned toolchain; a test fails
when that toolchain changes. Packing fails when an archive lacks one of these.
The bills of materials name none of these parts, nor the Microsoft C runtime,
and the release page says so.

Not yet: signed and notarised binaries, a signature file of its own over
`SHA256SUMS` (its attestation is one by Sigstore without a key), the other
channels and a measured size.

## Artifacts

| Target | Build |
| --- | --- |
| Linux x86_64 and aarch64 | static (musl) binaries |
| macOS x86_64 and aarch64 | universal or two binaries, signed and notarised |
| Windows x86_64 and aarch64 | `.exe`, signed |

Each release has: the archives, a `SHA256SUMS` file, a signature over it
(*proposal*: Sigstore keyless signing from the release workflow, so there is
no long-lived key to leak), a build provenance attestation, and an SBOM of
the binary's Rust dependencies.

## Channels

1. **GitHub Releases**: the source of truth for every channel below.
2. **Install script** (`install.sh`, `install.ps1`): downloads the archive for
   the platform, verifies the checksum and the signature, places the binary in
   a user directory, and prints what it did. It never pipes a second script
   and never needs root.
3. **cargo**: `cargo install scaffold-anything --locked` once the crates are
   published; the command stays `scaffold`
   ([decision 0023](decisions/0023-package-name.md)).
4. **npm wrapper** (*proposal*): `npx scaffold-anything` with per-platform optional
   packages, the common way for TypeScript users to run a native binary.
5. **Homebrew tap and winget** after the first stable release.

## Size

The catalog and all modules are embedded. They are not compressed yet. Text
compresses well; the budget is
20 MB per binary at the first stable release, measured in CI. If modules grow
past it (mobile projects carry binary assets), the fallback is a
versioned template bundle downloaded once, verified against a hash compiled
into the binary, cached per version. That keeps "same version, same bytes"
and adds one network request at first use, which then needs its own spec and
an offline answer.

## Versioning

Semantic versioning of the tool. A minor version may add options and update
pinned versions inside their major; a major version may change the generated
layout or a default. `scaffold update` explains, from the release notes
embedded in the binary, what a version change does to a generated project.

## Updates of the tool itself

No update check (see [security.md](../.principles/security.md)). Users
update through the channel they installed from.
