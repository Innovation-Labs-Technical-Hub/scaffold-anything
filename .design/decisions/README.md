# Decision records

Short records of decisions: context, decision, consequences. A record is
changed only by a new record that supersedes it. Numbers 0001–0011 cover the
tech lead's ten decisions and the tool's language; later records come from
the owner and from spikes.

| Record | Status |
| --- | --- |
| [0001. Modules with manifests, not one template per combination](0001-layers-not-templates.md) | Accepted (tech lead, decision 2) |
| [0002. Nothing is offered that CI does not test](0002-tested-options-only.md) | Accepted (tech lead, decision 3); amended by 0019 |
| [0003. Three ways in, one engine, deterministic output](0003-one-engine-three-entries.md) | Accepted (tech lead, decision 4) |
| [0004. Never destroy, never leave a partial project](0004-never-destroy.md) | Accepted (tech lead, decision 5) |
| [0005. Every version pinned in one catalog](0005-pinned-catalog.md) | Accepted (tech lead, decision 6); amended by 0019 |
| [0006. AGENTS.md as the only instructions; one skill source](0006-agent-instructions-one-source.md) | Accepted (tech lead, decision 7), with a refinement |
| [0007. Principles enforced by a tool per language](0007-executable-principles.md) | Accepted (tech lead, decision 8) |
| [0008. Command `scaffold`; English first, texts kept apart](0008-command-name-and-language.md) | Accepted (tech lead, decision 10); completed by 0023 |
| [0009. The tool is written in Rust](0009-rust-for-the-tool.md) | Accepted (task brief) |
| [0010. Ports described once, rendered per language](0010-neutral-port-schema.md) | Accepted (tech lead, decision 9); proven by a spike |
| [0011. Layout of generated projects](0011-generated-layout.md) | Accepted (tech lead, decision 1); amended by 0024 |
| [0012. The approved stack catalog](0012-stack-catalog.md) | Accepted (owner); completed by 0021 |
| [0013. The default TypeScript template starts from the owner's repository](0013-default-typescript-template-source.md) | Accepted (owner); completed by 0020 and 0022 |
| [0014. The BaaS branch is built on Next.js, modeled on next-forge](0014-baas-on-next-forge.md) | Accepted (owner) |
| [0015. MIT for this repository; users own generated projects](0015-licensing.md) | Accepted (owner) |
| [0016. Template sources are real projects with a rename table](0016-real-projects-as-sources.md) | Accepted; proven by a spike |
| [0017. Shared files are merged by structure; YAML is avoided](0017-structural-merging.md) | Accepted; proven by a spike |
| [0018. OpenSpec, initialised with project-scoped skills](0018-openspec-project-scope.md) | Accepted |
| [0019. What "tested" means, and stored lock files](0019-what-tested-means.md) | Accepted (tech lead) |
| [0020. TypeScript modules are wired by hand](0020-typescript-wiring-by-hand.md) | Accepted (tech lead) |
| [0021. Answers to the problems found in the stack catalog](0021-notes-on-the-stack-catalog.md) | Accepted (tech lead) |
| [0022. Parts of the owner's source template are contributed under MIT](0022-owner-contributes-under-mit.md) | Accepted (owner) |
| [0023. Published as `scaffold-anything`, run as `scaffold`](0023-package-name.md) | Accepted (tech lead) |
| [0024. Libraries always sit under their ecosystem](0024-ecosystem-level-in-libs.md) | Accepted (owner) |
| [0025. A set of answers without a stored lock file](0025-lock-file-of-an-untested-set.md) | Accepted (tech lead) |
| [0026. Packages of a TypeScript workspace are called `@repo/…`](0026-workspace-package-scope.md) | Accepted (tech lead) |
| [0027. Apps outside the browser use the session of the web app](0027-sign-in-outside-the-browser.md) | Accepted (tech lead) |
| [0028. The mobile app: layers in every feature, versions of its own](0028-mobile-app-with-expo.md) | Accepted (tech lead) |
| [0029. The desktop app shows the web app, built a second time](0029-desktop-app-with-wails.md) | Accepted (tech lead) |
| [0030. A release reads the runs of its commit](0030-release-from-proven-commit.md) | Proposed; which jobs count decided by the owner |
| [0031. The documentation site is built with Astro Starlight](0031-documentation-site.md) | Accepted (owner) |
