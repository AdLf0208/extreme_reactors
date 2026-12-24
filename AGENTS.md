# Working on a native Horizon mod

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

Read README.md and compatibility.json before editing, and read the campaign's
structure guide `../_shared/AGENT_MOD_STRUCTURE.md`: it explains the two formats
(`.hmod` content, `.hnmod` code, one file per registry project), the four source
roles (pure `runtime.rs`, glue `support.rs`, one private function per helper
file, the `horizon-mixin.toml` plan), the `[[module]]`/`[[injection]]` model,
packaging, and the platform limits already measured. Keep this repository
separate from Horizon and horizon-mixins. Only export committed pinned Horizon
sources into ignored target trees; never modify the original checkout or player
resources. Do not commit binaries, exported sources or Minecraft assets.

The Cargo library and injected runtime module share runtime.rs. Keep helper
functions small and gameplay logic testable there. All AST changes go through
horizon-mixins plan/apply; do not add string-based Rust source rewriting.
