## ADDED Requirements

### Requirement: Notices of what the toolchain links

Each archive of a release SHALL hold the notices of the Rust standard library of
the toolchain that built its command, and the license texts for the files of the
standard library itself. An archive for Linux SHALL also hold the notice of musl
and the license of LLVM's libunwind, which are linked into its command. A release
MUST NOT be assembled from an archive that lacks one of them.

#### Scenario: Notices of the toolchain in an archive

- **WHEN** an archive is unpacked
- **THEN** it holds the notices of the Rust standard library and their license texts, and one for Linux also holds the notice of musl and the license of libunwind

#### Scenario: Archive without a notice

- **WHEN** a packed archive lacks one of these notices
- **THEN** packing fails and names the archive and what it lacks

### Requirement: The release page says what the bills leave out

The page of a release SHALL say that the bills of materials do not name what the
toolchain links into the command: the Rust standard library, musl and libunwind
on Linux, and the Microsoft C runtime on Windows.

#### Scenario: Parts missing from the bills

- **WHEN** the notes of a release are written
- **THEN** they name these parts as not listed in the bills of materials
