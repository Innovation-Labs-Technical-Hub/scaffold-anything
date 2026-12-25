## Why

An archive of a release held the licenses of the Rust libraries in the command,
but not of what the toolchain links into it: the Rust standard library
everywhere, musl and LLVM's libunwind on Linux, and the Microsoft C runtime on
Windows.

## What Changes

- Each archive holds the notices of the Rust standard library of the toolchain
  that built its command, and the license texts they refer to.
- The Linux archives also hold the notice of musl and the license of libunwind.
- The Windows archives hold the terms for the Microsoft C runtime that is linked
  into their command, and the release page names that file.
- An archive without one of them is not handed over, so no release has it.
- The release page says that the bills of materials name none of these parts.

## Capabilities

### Modified Capabilities

- `release`: what an archive holds and what the release page says about it.

## Impact

Packing and the release page in `xtask`. The command itself does not change.
