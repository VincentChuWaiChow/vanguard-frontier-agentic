# Task 4.5: session trust bound to an execution manifest

Scope: task 4.5 in tasks.md, design.md D2, D5 and D10, verification V7 and V11,
and requirements R7.6, R15.1 to R15.3, R15.8 and R15.9. The owner chose on
2026-12-25 to keep the first alpha on Windows, macOS and Linux and to start this
task now. That choice covers this task only. Task 4.5 stays unchecked: its
dependencies 3.1, 4.3 and 4.4 are unchecked too.

## Decisions

Made before the code, from the approved design. Each one narrows what the
design leaves open; none changes it.

- **D-1, operations.** Three typed operations exist: run one package script,
  preview an export and apply an export plan. A grant covers one operation, so
  trusting a preview never trusts an apply. Custom `gates.toml` commands are
  not modelled and cannot be authorized here.
- **D-2, what is listed.** Always `package.json`, the lockfile and a project
  `.npmrc`. For an export: the exporter, every module it imports statically,
  and the data it reads (`catalog/`, `agents/`, `skills/`, and any harness file
  that agent metadata names elsewhere). For a package script: its `pre` and
  `post` scripts, every script it runs through `npm run`, every file a command
  names, the modules those files import, and every other file in the directory
  of each named file. The runtimes that start the work are listed with their
  resolved path and content hash: Node, and for a package script the npm CLI
  script and `python3` when a command uses it.
- **D-3, complete or incomplete.** Any load that reading cannot follow makes
  the inventory incomplete, and says which file and why. A package script is
  always incomplete, because npm starts it through a configured shell and its
  own user and global settings. So a validation run needs a new trust decision
  every time. An export is complete only while the exporter imports nothing but
  its own files and Node modules that cannot load code or start programs.
- **D-4, what a grant is.** Trust for a complete inventory covers that exact
  revision for the session. Trust for an incomplete one covers one launch and
  is used up by it. Neither is ever written to disk.
- **D-5, when it is checked.** The launch check lists everything again from
  disk. It never accepts an inventory from the caller. A changed, unreadable or
  unestablished inventory removes the grant, so restoring the old bytes does
  not bring the trust back.
- **D-6, what this does not stop.** The scan is for honest code. A trusted
  script has the user's full permissions and could hide what it loads. The
  files are read one after another, so a program running as the same user could
  change one between the check and the launch.

## Observable checks defined before implementation

1. Selecting, refreshing and reviewing trust start no helper and write
   nothing. Fake Node, npm and Python files that would leave a marker if they
   ran leave none, and the checkout is byte-identical afterwards.
2. An export inventory on a fixed fixture equals a hand-written path list, and
   each hash equals one computed by the test. The same scan on this
   repository's real exporter is complete.
3. A package script inventory follows `npm run` chains, `pre` and `post`
   scripts, `node`, `node --test`, `python3 <file>` and
   `python3 -m unittest discover -s <dir>`. A cycle of scripts ends.
4. Each of these makes an inventory incomplete and names the file: dynamic
   `import()`, `require`, an installed package, a Node module that starts
   programs or loads code, a symbolic link in a listed tree, a missing
   lockfile, a missing imported file, shell syntax that is not followed, and a
   command that is not recognized.
5. After trust in a complete inventory, two launches are authorized without a
   second decision. After each single change (exporter, imported module,
   `package.json`, lockfile, data file, Node itself, an added file, a removed
   file) the launch is refused, the change is named, and restoring the old
   bytes still needs a new decision.
6. After trust in an incomplete inventory, one launch is authorized and the
   next one is refused.
7. Selecting another checkout, or the same one again after it, ends the trust.
   A decision shown for the old checkout is refused. A checkout directory
   replaced by another at the same path is refused.
8. Trust alone launches nothing: approving returns no launch. The launch comes
   only from a separate request, holds the resolved Node path from the
   inventory, a fixed argument list and a filtered environment.
9. A preview launch cannot carry `--apply-plan`. An apply launch takes one
   absolute plan path. A package script takes no arguments. A script name that
   is an option or shell text is refused.
10. A missing runtime, script, or package file refuses with the reason and
    starts nothing. A file name that is not valid Unicode, a special file and
    an oversized file refuse or are named; none hangs or is skipped silently.
11. The trust types have no serialization and the decision and launch types
    cannot be copied, checked at compile time.
12. The prompt carries the statement about ordinary local permissions, the
    declared effects of the operation, and every reason the inventory is
    incomplete.
13. One real launch: the authorized preview of the real exporter in a temporary
    package runs with the installed Node and returns a `vfa-export/1` plan
    without writing the target.

## Graders

From `tools`: `cargo test --locked -p vfa-engine --test execution_trust`, the
unit tests in `execution_manifest.rs`, then the full gates in CLAUDE.md. Each
refusal is also checked by breaking the code it depends on and seeing the test
fail. Linux results do not stand in for Windows or macOS.

## Built (2026-12-25)

- `tools/vfa-engine/src/engine/execution_manifest.rs`: `ExecutionManifest::observe`
  lists the files and runtimes of one `HelperOperation`, with hashes, a revision
  digest and every `Uncertainty`. Reads go through the same bounded, no-follow
  reader that integrity findings use (`SafeRoot` in `findings.rs`, now shared).
- `tools/vfa-engine/src/engine/trust.rs`: `TrustLedger` with `review`, `approve`
  and `authorize`. `authorize` returns one `AuthorizedLaunch`, which holds the
  `ProgramSpec` to start.
- `tools/vfa-engine/tests/execution_trust.rs` and unit tests in the manifest
  module.

Added after the first code review of the finished work:

- **Runtimes.** A Node that is a script or carries another program's name (asdf,
  nodenv, Volta, mise) makes the inventory incomplete, so it is trusted for one
  launch, and it is started under the name it was found by. This is not the
  shim-aware resolver that `unix-helper-resolver-proposal.md` describes.
- **Commands.** `npm run <name>` with any further word, a directory, and a file
  pattern are named as not followed.
- **Node globals.** `fetch`, `WebSocket`, `EventSource`, `process.execve` and
  `process.binding` make an inventory incomplete without any import.
- **Display.** Text from the checkout is shown on one line, with line breaks,
  invisible and direction-changing characters replaced (`sanitize_line`).

Added after six more reviews, which read the fixes above as well:

- **Programs by name.** npm's shell finds `node`, `npm` and `python3` by name.
  Settings do not reach it, and npm puts `node_modules/.bin` of the checkout and
  of every directory above it before PATH. This repository has such an entry
  today: `semantic-release` installs its own npm, so `npm run validate` is
  started by one npm and every `npm run` inside it by another. Whatever the
  shell would find is now listed and hashed beside the programs that start npm.
  One that cannot be read is named. The lookup covers relative PATH entries and,
  on Windows, the current directory and the default `PATHEXT`, which the launch
  passes on in place of the caller's.
- **Listed, not refused.** The first version refused a script whose Node or
  Python was not the one in the settings. That blocked runs that R15.9 only
  asks to disclose, so it is gone. What is still refused is a run that certainly
  needs a runtime that is neither on PATH nor installed as a package (R7.3). A
  script that only might run, or a command that only mentions Python, gets a
  line in the prompt instead.
- **Commands that are not followed.** Such a command is shown in full. The files
  it mentions are listed when they can be read, without what they import. The
  package scripts it runs through npm are read as scripts that might run, and a
  file of theirs that cannot be read does not end the listing. After a `cd`, the
  rest of a script is not followed, and what it mentions is still looked up from
  the checkout root, so a file of another directory can be missing from the list.
- **Arguments.** A command is shown as not followed completely when its arguments
  hold anything but plain words that name nothing in the checkout, or `unittest`
  options other than `-p` and `-v`.
- **`.npmrc`.** A project setting that is not on a short list of harmless ones
  makes a package script incomplete, such as `node-options`, which npm passes to
  every Node it starts. Nothing else from the file is shown, since it can hold
  credentials.
- **Small Node.** A `node` under 16 MiB makes the inventory incomplete. Volta's
  stand-in for `node.exe` (2.0.2) is 5.7 MB, Debian 13's `node` is 27 kB and
  loads `libnode`, and the official Windows builds checked (18.20.8, 20.19.0,
  22.21.0, 24.12.0) are 64 to 90 MB. So with Debian's own Node, an export asks
  every time. The Scoop and Chocolatey stand-ins were not checked, and none was
  run.
- **Scan.** `process.binding` as a property or a destructured name,
  `crypto.setEngine`, and code after a string that continues onto a line
  starting with `//`. Taking `binding` out of `process` beside a string that
  holds a brace is not noticed.

Added after the first Windows run of the tests and a Codex review, both on
PR 283:

- **Names a system does not allow.** Windows refuses some characters in a file
  name, and every system refuses one that is too long. A script that imported
  such a name ended the listing, so nothing could be trusted. It is a missing
  file now, like any other name that leads nowhere. The Windows run showed this.
  Integrity findings still report such an entry as unavailable. A directory
  nested so deeply that its whole path is too long is named.
- **Module format.** Node takes a `.js` file for a module or not, as the nearest
  `package.json` above it says, and a file without an ending too. So that file
  is listed. A nearer one that appears later ends the trust, and one that is a
  link is named. A `.mjs` or `.cjs` file does not need one, and the exporter
  imports only `.mjs` files today.
- **Limit.** Links and special files count toward the 50,000 entries as well. A
  directory counts once, however many scripts are in it. Before, `npm run
  validate` here used 18,375 of them for 3,466 files, and now 3,883.
- **Unreadable programs.** An installed program that would start but cannot be
  read is named, also when PATH has no other one. On Windows, the stand-in for a
  Python that is not installed is still refused where Python is needed, and so
  is a link that leads nowhere.
- **Endings.** `node tool` starts `tool.js`, `tool.json` or `tool.node` when no
  file is called `tool`. Such a script is followed now. Before, the listing
  called it missing. No script here is started that way.

Correction to check 4: a missing lockfile makes a package script incomplete, not
an export. The exporter loads no installed package, and one that did would be
incomplete for that reason. A lockfile that appears later still ends the trust.

## Evidence (Linux x86_64, unless it says otherwise)

- `execution_trust`: 34 passed, as root and as an ordinary user. Manifest unit
  tests: 5 passed.
- Windows: the first CI run, of commit `e9032574`, passed 22 of the 23 tests that
  `execution_trust` had there. The other one showed the fault with names above.
  The final tests were only compiled, linted and run under Wine 9 here: 27 of 28
  passed, and the last one needs an installed Node. Wine makes no file links, so
  the check for a link that leads nowhere can only be shown on real Windows. The
  CI runs of PR 283 show the final code on Windows and macOS.
- Deliberate breaks of the code, one at a time. Before the reviews: 36, of which
  two survived at first (Python was not required for a plain `python3 <file>`
  command, and a wider environment filter). After the reviews: 55 of the code
  they added, of which three survived at first. After the Windows run and the
  Codex review: 27, of which one survived at first. Tests were added or extended
  for five of the six. The sixth is the filter on the caller's `PATHEXT`, which
  only Windows can show.
- On this repository, release build, real Node, files already cached: an export
  preview lists 12,948 files (57 MB) in 0.36 s and is complete. `npm run
  validate` lists 3,466 files in 0.21 s, follows every command in the pipeline,
  names a second npm, and is incomplete, as D-3 says it always is.
  `manifest:write:all`, whose commands are joined with `&`, lists 3,418 files.
  One machine: a measurement, not a performance claim.

## Open

- Nothing uses this yet. `EngineClient::start_process` still starts any
  `ProgramSpec` it is given; tasks 5.3 and 5.4 must take theirs from
  `AuthorizedLaunch`, and the trust dialog belongs to 6.6 and 6.7.
- The plan file of an apply is not part of the manifest. Binding it to the
  confirmed preview is task 5.3.
- Listing cannot be cancelled. It took under a second here; a slow disk or a
  virus scanner that opens 13,000 files was not measured.
- A file that a command writes, such as the `log` of `| tee log`, is listed like
  one it reads. If it changes between the approval and the launch, the user is
  asked again.
- What npm reads from user and global settings is named as not listed, always.
- Custom `gates.toml` commands have no operation here (D-1).
- Not run on Windows or macOS by hand. CI runs these tests there headlessly.
  Task 4.5 stays unchecked.
