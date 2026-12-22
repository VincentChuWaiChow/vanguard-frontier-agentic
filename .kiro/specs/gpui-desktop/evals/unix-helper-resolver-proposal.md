# Proposal: shim-aware Node and npm resolution on Linux and macOS (not approved)

Status: proposal only. Nothing here is implemented or approved. Upstream
sources were fetched on 2026-12-19 from each project's default branch, so
source line numbers can drift.

## 1. The problem

- D5 says: "For all OSes launch installed Node plus an explicitly resolved
  `npm-cli.js`" (`design.md:283-284`).
- `spawn_resolved` routes `node` and `npm` through the resolver on Windows
  only (`tools/vfa-engine/src/gates/executor.rs:102-110`, used at `:156`).
  On Linux and macOS a gate still launches the bare name from PATH.
- Why: the Fable review, item (b), found that Unix routing broke shim
  managers that need PATH lookup and argv[0]
  (`evals/windows-native-continuation.md:760-766`).
- The resolver admits a PATH `node` only after canonicalizing it
  (`helper_runtime.rs:533-542`, via `ProgramSpec::resolve`). For a multi-call
  shim the canonical file is the manager binary, so the launch loses the
  name `node`.
- It finds `npm-cli.js` beside the canonical node, or through a PATH `npm`
  whose canonical target is named `npm-cli.js` (`helper_runtime.rs:300-388`;
  `evals/task-4.4.md:19-23`). A shim `npm` never meets either rule.
- The Unix environment allowlist keeps only ten variables
  (`helper_runtime.rs:592-595`). Manager variables such as `ASDF_*` would be
  dropped if routing came back.

## 2. How each manager exposes `node`

| Manager | What PATH holds | What the shim needs | Source |
| --- | --- | --- | --- |
| nvm | Real version directory put on PATH by a sourced shell function | Nothing at launch; `nvm` itself is a shell function, not a binary | [1] lines 278, 1002, 442-445 |
| fnm | A per-shell symlink to the version directory; `<link>/bin` is prepended to PATH | Nothing at launch | [2] lines 40-75 |
| volta | `node` is a symlink to the `volta-shim` binary | argv[0]: the shim takes the tool name from argv[0]'s file name | [3] lines 84-110; [4] lines 106-115 |
| asdf | `node` is a generated bash script: `exec asdf exec "node" "$@"` | `bash` and `asdf` on PATH; `ASDF_*` variables (named, not listed) | [5] lines 345, 457-467; [6] |
| mise (shims) | `node` is a symlink to the `mise` binary | argv[0]: mise acts as a shim when its command is not `mise` | [7]; [8] line 175 |
| mise (activate) | Real `installs/node/<v>/bin` directory prepended to PATH | Nothing at launch | [7] |
| n | Real files copied into one prefix, `/usr/local/bin` by default | Nothing at launch | [9] "How It Works" |
| Homebrew | `bin/node` symlinked from the prefix into its keg in the Cellar | Nothing at launch | [10] |
| Distro packages | Debian ships `/usr/bin/npm` and `/usr/share/nodejs/npm/bin/npm-cli.js` | Unverified whether `/usr/bin/npm` is a symlink | [11] |

Notes:

- Node's own install script links `bin/npm` to
  `../lib/node_modules/npm/bin/npm-cli.js` ([12] lines 106-119). That nvm,
  fnm and n keep this link is inferred, not checked per manager.
- A mise shim whose version is missing can auto-install it, or fall back to
  the next `node` on PATH, by default ([7], "How shims work"). That is a
  download or a different binary that the user did not pick in this app.
- Each manager has a read-only lookup: `volta which` "will unwrap Volta's
  shims" ([13]); `mise which` prints "the real path ... bypassing shims"
  ([14]); `asdf which` returns the path to the current version ([6]);
  `nvm which` prints the path of a version ([1] lines 442-445).

## 3. Options

### A. Follow links and accept only a real `node`

Canonicalize the PATH entry (as today), then accept it only if the target
is named `node` and starts with a native header (ELF or Mach-O). Read a
few bytes; run nothing. Anything else is refused with a named reason.

- Security: no shell, no script, no manager binary runs.
- Determinism: depends only on the file system.
- D5: full compliance where it accepts.
- Cost: volta, asdf and mise-shim users get an error, not a launch. That is
  the regression item (b) removed.

### B. Classify, then launch the unresolved PATH entry for shims

Classify each PATH hit without running it:

- `direct`: canonical target named `node`, native header. Launch the
  canonical file and resolve `npm-cli.js` as today.
- `multi-call shim`: native, but the canonical name is not `node` (for
  example `volta-shim` or `mise`). Launch the absolute, unresolved PATH path,
  so argv[0] still ends in `node`. Launch `npm` the same way from the same
  directory.
- `script shim`: the file starts with `#!`. Launch the unresolved path; the
  kernel runs the user's own shim.

Record the PATH entry, the canonical target, the class and a hash of the
shim file in the `ExecutionManifest`. Mark the runtime identity incomplete,
which D5 already allows ("mark it incomplete and require execution-specific
trust", `design.md:264-267`).

- Security: no shell string. A script runs only when it is the user's own
  shim, and the trust dialog names it.
- Determinism: the class depends only on files. The version a shim picks
  depends on the working directory and the manager's config; disclose that.
- D5: deviates for shims only, with a recorded reason.

### C. Ask the manager for the real path

Run `volta which node`, `mise which node` or `asdf which node`, then launch
the printed path as `direct`.

- Security: runs a manager binary, and for asdf a shell script, at resolve
  time. D5 forbids spawning on browse (`design.md:253-256`), so this may run
  only after trust.
- Determinism: output depends on the cwd and the manager's config.
- D5: launches installed Node, but skips what the shim adds: mise `[env]`
  ([7]) and Volta's cleaned environment ([15]). The run would differ from a
  terminal run.

## 4. Recommendation: option B

B restores D5 for direct installs (nvm, fnm, n, Homebrew, mise activate,
and likely distro packages). It keeps shim users working, records why, and
never runs anything during resolution. Option C can be a later, opt-in step.

Negative tests (Node-free fixtures; files are never run):

- PATH `node` linked to a native-header file named `mise`: class
  `multi-call shim`; the spec's program is the link path, not the target.
  A mutant that launches the canonical target must fail this test.
- PATH `node` that is `#!/bin/sh` and writes a marker when run: class
  `script shim`; the marker is absent after resolution.
- A `node` target with no native header and no `#!`: refused, with reason.
- A relative PATH entry: skipped, as today.
- A shim `npm` with a `direct` node: still `NotNpmCli`, as today.
- On Windows, behaviour and tests are unchanged.

Positive tests:

- nvm/n-style prefix: `bin/node` (native header) and `bin/npm` linked to
  `../lib/node_modules/npm/bin/npm-cli.js`: class `direct`, npm CLI found.
- Homebrew-style link from the prefix into a Cellar keg: class `direct`.
- Field probes on a Linux and a macOS host with volta, asdf and mise
  installed: record class, launch and output in `evals/`. Unit tests do not
  prove a live install.

## 5. Open questions for the owner

1. Is a recorded D5 deviation for shim classes acceptable, or must shim
   users set explicit `node` and `npm-cli.js` paths?
2. Should the Unix allowlist gain manager variables (`ASDF_*`,
   `VOLTA_HOME`, `MISE_*`)? Which ones each shim needs is unverified.
3. Should mise auto-install and system fallback be refused, or disclosed?
4. Should a Debian-style `nodejs` target name count as `direct`?
5. Is option C wanted later, as an opt-in after trust?
6. nodenv is named in `executor.rs:105` but is not researched here.

## Sources

1. nvm README: <https://github.com/nvm-sh/nvm/blob/master/README.md>
2. fnm `src/commands/env.rs`: <https://github.com/Schniz/fnm/blob/master/src/commands/env.rs>
3. Volta `crates/volta-core/src/shim.rs`: <https://github.com/volta-cli/volta/blob/main/crates/volta-core/src/shim.rs>
4. Volta `crates/volta-core/src/run/mod.rs`: <https://github.com/volta-cli/volta/blob/main/crates/volta-core/src/run/mod.rs>
5. asdf `internal/shims/shims.go`: <https://github.com/asdf-vm/asdf/blob/master/internal/shims/shims.go>
6. asdf docs, Core and Versions: <https://asdf-vm.com/manage/core.html>, <https://asdf-vm.com/manage/versions.html>
7. mise docs, Shims: <https://mise.jdx.dev/dev-tools/shims.html>
8. mise `src/shims.rs`: <https://github.com/jdx/mise/blob/main/src/shims.rs>
9. n README: <https://github.com/tj/n>
10. Homebrew home page, "What Does Homebrew Do?": <https://brew.sh/>
11. Debian npm file list (bookworm): <https://packages.debian.org/bookworm/all/npm/filelist>
12. Node `tools/install.py`: <https://github.com/nodejs/node/blob/main/tools/install.py>
13. `volta which`: <https://docs.volta.sh/reference/which>
14. `mise which`: <https://mise.jdx.dev/cli/which.html>
15. Understanding Volta: <https://docs.volta.sh/guide/understanding>

Unverified: Debian link targets for `/usr/bin/npm` and `/usr/bin/node`;
that nvm, fnm and n keep Node's `bin/npm` link; Homebrew's `npm-cli.js`
path inside the keg; which environment variables each shim needs; whether
Volta downloads a missing pinned version when a shim runs.
