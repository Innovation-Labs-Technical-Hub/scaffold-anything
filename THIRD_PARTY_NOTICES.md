# Third-party notices

This repository is licensed under the MIT License (see `LICENSE`). It
contains the third-party material listed below, each under its own license.

Dependencies that are installed by a package manager and not committed
(Rust crates in `Cargo.lock`, npm packages in `package-lock.json` files)
are not listed here; their licenses are checked by `cargo deny` for Rust and
recorded in [`.design/stack-catalog.md`](.design/stack-catalog.md) for the
stacks the tool generates.

## OpenSpec skills and configuration

- Source: OpenSpec, https://github.com/Fission-AI/OpenSpec, npm package
  `@fission-ai/openspec` version 2.4.2, written by its `init` command.
- Paths: `.agents/skills/openspec*/`, their generated copies in
  `.claude/skills/openspec*/`, `openspec/config.yaml`, and
  `modules/base/skills/openspec*/`, which every generated project receives
  together with this notice.
- License: MIT.

```text
MIT License

Copyright (c) 2025 FISSION AI INC

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Contribution of the owner

- Source: an existing repository of this repository's owner, private and
  therefore not named here.
- Paths: `modules/library/database/`, `modules/library/tenancy/` and
  `modules/feature/tenancy/` are adapted from it. What was taken and how it
  was checked is in
  [`.design/default-typescript-template.md`](.design/default-typescript-template.md).
- License: MIT, the license of this repository. The owner contributes these
  parts under it, as recorded in
  [decision 0022](.design/decisions/0022-owner-contributes-under-mit.md).

## musl notice

- Source: musl 1.2.5, https://musl.libc.org, the file `COPYRIGHT` of tag
  `v1.2.5`. It is the version the Rust 1.100.1 toolchain links into Linux
  programs.
- Path: `xtask/notices/musl-COPYRIGHT.txt`, unchanged. The Linux archives of a
  release hold it as `MUSL_COPYRIGHT.txt`.
- License: MIT for musl as a whole; the file says which parts are under other
  terms.

## libunwind license

- Source: LLVM, https://github.com/rust-lang/llvm-project, the file
  `libunwind/LICENSE.TXT` of commit
  `0a5579eb649d3634a9c30ac873300cc2944fa070`, the one Rust 1.100.1 is built
  from.
- Path: `xtask/notices/libunwind-LICENSE.txt`, unchanged. The Linux archives of
  a release hold it as `LIBUNWIND_LICENSE.txt`.
- License: Apache-2.0 with LLVM exceptions; older parts under the University of
  Illinois/NCSA or the MIT license.

## Apache License text

- Source: The Apache Software Foundation,
  https://www.apache.org/licenses/LICENSE-2.0.txt.
- Path: `modules/license/apache/files/LICENSE`, given to projects whose user
  chose this license. Only the copyright line of its appendix is filled in.
