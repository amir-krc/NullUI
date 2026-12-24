# NullUI contributor rules

For work **inside this repository**. To build an app with NullUI, read [AGENTS.md](../../AGENTS.md).

Read [code-quality.md](code-quality.md) before changing code. For Linux GUI
checks read [linux-testing.md](linux-testing.md).

- Before changing liquid glass, read `crates/nullui-effects/AGENTS.md`.
- Write the least code that cleanly solves the current step.
- Keep every `.rs` file at 600 physical lines or fewer.
- Split by responsibility; do not create folders or abstractions speculatively.
- Put all tests in `tests/`, mirroring paths under `src/`; test code is forbidden
  under `src/`.
- Add dependencies only to the crate that uses them.
- Keep the renderer/runtime independent from any future DSL.
- Document every new function and method with accurate Rustdoc, and update that
  documentation whenever its signature or behavior changes. Explain the
  purpose of each parameter and return value, and document applicable errors
  and panics.
- During implementation, run only the directly affected crate/tests and measure
  behavior with `cargo nextest run --all-features`. Keep feature flags identical
  between targeted runs so Cargo reuses one artifact variant. Do not repeatedly
  run the whole workspace.
- Never run LLVM coverage concurrently; its instrumented target is shared and
  concurrent variants waste compilation time and disk space.
- Run `./scripts/quality.sh` exactly once after the implementation is complete
  and immediately before committing; nothing passes below 85% on any coverage
  metric.
