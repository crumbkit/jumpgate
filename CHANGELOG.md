# Changelog

This file records the changes to jumpgate that a workspace may need to act on.

## Unreleased

### Retired

- jumpgate is retired, and this is its last changelog entry. No further
  release will be cut, so the release workflow is removed. The code stays
  so that its history stays readable.
- `mxv needs`, in mxv 0.10.0 or later, reads and checks the `[needs.*]`
  and `[provides.*]` tables of `mxv.toml`, and the multiverse library owns
  their schema and parser.
- Board's built-in `service-map` plugin gives the view of needs and
  provides across repositories. It ships in the first Board release after
  0.1.9, and a board enables it once with
  `board plugin enable service-map`. `board service-map publish` needs mxv
  0.10.0 or later on `PATH`; `board service-map list` runs nothing else.
- jumpgate's matcher, its target and binding records, `jumpgate resolve`,
  `jumpgate check` and the `jumpgate/plan/v1alpha1` plan have no
  successor.
- The agent skill that `jumpgate skills install` writes now says that
  jumpgate is retired and names the commands that replace it. No release
  carries this skill, so a copy installed by jumpgate 0.1.0 keeps telling
  agents to run `jumpgate needs`, `resolve` and `check`. To remove it,
  delete the `jumpgate` folder from each agent skills directory that holds
  one: `~/.claude/skills/jumpgate`, `~/.agents/skills/jumpgate` and
  `$CODEX_HOME/skills/jumpgate`, where `CODEX_HOME` defaults to `~/.codex`.

### Added

- jumpgate publishes a compliance report. `standards.toml` adopts the Rust
  standards and the rules of crumbkit's standard for the crumbkit crates
  jumpgate uses, in `crumbkit-standards.toml`. CI's `lane` job judges
  KIT-2, KIT-4, KIT-5, KIT-6, KIT-7, KIT-DUR-1, KIT-DUR-2, KIT-PROC-1 and
  KIT-SKILL-1 through `scripts/compliance-results.sh`, and a review in
  `standards.toml` judges KIT-1 and KIT-3. The `lane` job now also runs on
  the daily schedule and checks the embedded skill's command lines.

### Changed

- jumpgate takes crumbkit 0.6.5.

### Fixed

- The summary line of `jumpgate resolve --out <file>` counts the needs bound
  to commands as well as units, and names both counts, such as
  `Bound 1 needs in 0 units and 3 commands.` It used to count units only, so
  a plan that bound needs only to commands reported that it bound nothing.

## 0.1.0

### Added

- `jumpgate needs --repo <path>...` reads the `mxv.toml` and `starmap.toml`
  files of each checkout and writes the needs, provides and units they give
  to a store. It replaces the records of each app it reads without a refusal
  and keeps the records of an app whose declaration it refuses, which it
  reports with a code, file and line.
- `jumpgate resolve --target <name>` matches the needs in the store to its
  provides for one target and writes the plan, `jumpgate/plan/v1alpha1`, which
  holds references and never a secret value. It lists the needs that nothing
  binds before the units, and exits with 1 when a need that fails when
  unbound has no provide.
- `jumpgate check <plan>` reads one plan, whichever matcher wrote it, and
  runs six checks on it. Unless `--plan-only` is given, it also compares the
  plan with the store.
- The default store is the personal board, read and written through the
  `board` command. `--board <dir>` names another board, and `--store <dir>`
  names a directory of JSON files, which works with no board.
- An app declares what it requires in `[needs.<name>]` and what it supplies in
  `[provides.<name>]` of `mxv.toml`. The first kind of provide is `socket`,
  and `resolve` binds a need of that name to the stored socket path under the
  checkout.
- Each `[service.<name>]` of `mxv.toml` that a process lists in `needs` gives
  a need for its endpoint variable and a provide of the workspace. The matcher
  refuses to bind a service need to a provide of another kind, and a service
  need on a cloud target with no binding record is stated as `local_only` in
  the plan.
- A process in `mxv.toml` can name the `starmap.toml` it reads with an
  optional `starmap` key, as a path from the root of the checkout. A named
  file that the checkout lacks is refused with
  `jumpgate::declaration::starmap_missing`. `jumpgate needs` lists each
  git-tracked `starmap.toml` that no process reads under "No process reads:".
- `jumpgate skills install` and `jumpgate completion install` install the
  agent skill and the shell completion.
