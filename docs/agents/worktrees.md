# Worktrees and local checks

Read this guide before running builds in more than one checkout, or before changing
where a script builds.

## Build folders

`.cargo/config.toml` sets `build.build-dir` to `{workspace-root}/target`, so every
checkout compiles into its own folder even when `CARGO_TARGET_DIR` points several
of them at one. Cargo tells workspace crates apart only by relative path and file
time; sharing intermediates lets one worktree run another's code without a
warning. `.shots/isolation/test_worktree_isolation.py` guards this.

- Leave `CARGO_TARGET_DIR` unset. Finished binaries still go there, so a second
  checkout can overwrite the executable the first one is about to launch.
  `.shots/rebuild.ps1` and `.shots/native_capture.py` do not rely on it.
- `--target-dir` moves only finished artifacts. A script that needs a clean build
  in a temporary folder must also set `CARGO_BUILD_BUILD_DIR` to that folder.
- A new worktree starts cold. `python3 .shots/seed_target.py` copies the
  third-party crates a sibling checkout already compiled;
  `.shots/check_changed.py` and `.shots/rebuild.ps1` run it for you.

## Checks before pushing

`python3 .shots/check_changed.py` runs the checks the changed files can break:
format, Clippy, audits, generated files and the affected tests. It leaves out the
gallery interaction sweep unless you pass `--sweep`. It ends by naming what it
left to CI, which selects jobs by changed path on pull requests.

`.github/workflows/advisories.yml` runs cargo-deny's advisory check every Monday,
because CI runs cargo-deny only when a change touches the workspace.
