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

- **WHEN** a packed archive lacks one of these notices or, for Windows, the terms for the Microsoft code
- **THEN** packing fails and names the archive and what it lacks

### Requirement: Terms for the Microsoft code

Each archive for Windows SHALL hold the terms that the person who gets its command
agrees to for the code of the Microsoft C runtime linked into it, with the
copyright notice of the tool. A release MUST NOT be assembled from a Windows
archive that lacks them. The page of a release SHALL name the file that holds
them.

#### Scenario: Terms for the Microsoft code

- **WHEN** an archive is unpacked
- **THEN** one for Windows holds the terms for the Microsoft code with the copyright notice of the tool, and one for another system holds none

#### Scenario: Terms named on the release page

- **WHEN** the notes of a release are written
- **THEN** they name the file of a Windows archive that holds the terms for the Microsoft code

### Requirement: The release page says what the bills leave out

The page of a release SHALL say that the bills of materials do not name what the
toolchain links into the command: the Rust standard library, musl and libunwind
on Linux, and the Microsoft C runtime on Windows.

#### Scenario: Parts missing from the bills

- **WHEN** the notes of a release are written
- **THEN** they name these parts as not listed in the bills of materials

## MODIFIED Requirements

### Requirement: An archive for each system

A release SHALL hold one archive for each of Linux, macOS and Windows on x86_64
and on aarch64, and a `SHA256SUMS` file that names every archive. An archive
SHALL hold the command and the licenses of the tool and of everything that is
built into it.

#### Scenario: Download and check

- **WHEN** a tester downloads the archive of their system and `SHA256SUMS` and runs the documented commands
- **THEN** the check reports the archive as correct, the archive unpacks into one directory, and the command at the documented path in it prints the version of the release for `--version`

#### Scenario: Licenses in the archive

- **WHEN** an archive is unpacked
- **THEN** it holds the license of the tool, its third-party notices, the license files of every library linked into the command and the notices of what the toolchain links into it

### Requirement: A bill of materials for each system

A release SHALL hold, for each archive, a CycloneDX bill of materials of the
command in it: every Rust library from elsewhere that it depends on, with
version and license, and which needs which. Libraries only for tests and build
scripts are left out. What the toolchain links into the command is not named: the
Rust standard library, musl and libunwind on Linux, and the Microsoft C runtime
on Windows. `SHA256SUMS` SHALL name it.

#### Scenario: Bill of materials

- **WHEN** a release is assembled
- **THEN** each archive has beside it the list of the libraries its command is built with, the checksums name the list, and a release without one is refused
