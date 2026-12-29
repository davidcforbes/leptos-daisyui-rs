# Unmaintained libraries: need, choice, and work

Decision record for ldui-9ler, researched 2026-12-29. This is an internal,
`publish = false`, path-dependent Leptos 0.8 CSR library, re-vendored by
4iiz-Office. The showcase and native browser-test drivers are separate consumers.

The ldui-9ler description requires removal or replacement, not indefinite
retention. Chrono's replacement is already decided: "Switch to jiff now"
(2026-11-18, kit-1bkn, quoted in ldui-9ler). This record does not reopen that
choice. It records implementation work, not new owner approvals.

No dependencies or code change in this patch. Chrono replacement breaks public
types; Leptos needs a coordinated dependency update and consumer proof; image's
feature fix belongs to PixelProof. Even the small showcase feature reduction
cannot be checked against the full locked graph in this environment because an
existing package is missing offline. Cargo.lock is unchanged and needs no
regeneration for this documentation patch. The drafts below require their own
lockfile updates and gates. No builds, formatting, linting, tests, cargo-deny,
or Beads operations ran here.

## Evidence and boundaries

### Commands and results

All Cargo commands used `--locked --offline`; none attempted online resolution.
The initial parallel queries waited for Cargo's shared package-cache lock, then
completed. These are the exact primary queries (exit status in the last column):

| Command | Result |
| --- | --- |
| `cargo tree --locked --offline -i chrono -p leptos-daisyui-rs --target all -e normal,build` | 0; direct normal dependency |
| `cargo tree --locked --offline -i chrono -p leptos-daisyui-rs --target all -e dev` | 0; nothing to print |
| `cargo tree --locked --offline -i chrono -p leptos-daisyui-showcase --target all -e normal,build` | 1; missing cached cookie 0.18.3 |
| `cargo tree --locked --offline -i paste -p leptos-daisyui-rs --target all -e normal,build` | 0; Leptos family |
| `cargo tree --locked --offline -i paste -p leptos-daisyui-rs --target all -e dev` | 0; nothing to print |
| `cargo tree --locked --offline -i paste -p leptos-daisyui-showcase --target all -e normal,build` | 1; missing cached cookie 0.18.3 |
| `cargo tree --locked --offline -i proc-macro-error2 -p leptos-daisyui-rs --target all -e normal,build` | 0; four macro consumers |
| `cargo tree --locked --offline -i proc-macro-error2 -p leptos-daisyui-rs --target all -e dev` | 0; nothing to print |
| `cargo tree --locked --offline -i proc-macro-error2 -p leptos-daisyui-showcase --target all -e normal,build` | 1; missing cached cookie 0.18.3 |
| `cargo tree --locked --offline -i paste -p leptos-daisyui-rs --target all -e normal,build,dev` | 0; additionally rav1e/image/PixelProof |
| `cargo tree --locked --offline -i image -p leptos-daisyui-rs --target all -e features` | 0; PixelProof enables default/AVIF |
| `cargo tree --locked --offline -i chrono -p leptos-daisyui-rs --target wasm32-unknown-unknown -e normal,build` | 0; direct normal dependency |
| `cargo tree --locked --offline -i paste -p leptos-daisyui-rs --target wasm32-unknown-unknown -e normal,build` | 0; same Leptos parents |
| `cargo tree --locked --offline -i proc-macro-error2 -p leptos-daisyui-rs --target wasm32-unknown-unknown -e normal,build` | 0; same four macro consumers |
| `cargo tree --locked --offline -i chrono -p leptos-daisyui-rs --target x86_64-pc-windows-msvc -e normal,build,dev` | 0; direct normal dependency |
| `cargo tree --locked --offline -i paste -p leptos-daisyui-rs --target x86_64-pc-windows-msvc -e normal,build,dev` | 0; Leptos plus image/PixelProof |
| `cargo tree --locked --offline -i proc-macro-error2 -p leptos-daisyui-rs --target x86_64-pc-windows-msvc -e normal,build,dev` | 0; same four macro consumers |
| `cargo metadata --locked --offline --format-version 1` | 1; missing cached cookie 0.18.3 |

The failed queries reported:

```text
error: failed to download `cookie v0.18.3`

Caused by:
  attempting to make an HTTP request, but --offline was specified
```

`-e dev` alone follows only dev edges: it does not find a normal dependency
below a dev dependency. Its empty output does NOT prove these crates are absent
from tests. The combined `normal,build,dev` queries establish that closure.
Upstream crates' own dev dependencies are not inherited by their consumers.

Trees below paste the successful output with absolute worktree paths removed,
repeated branches trimmed, and `(*)` retaining Cargo's duplicate-subtree meaning.
Showcase paths are explicitly reconstructed from Cargo.lock, demo/Cargo.toml,
and published manifests; they are not claimed as successful tree output.

No relevant path has a Cargo `build-dependencies` edge. Normal dependencies on
proc-macro crates still execute on the compiler host, including during a Wasm
build. All library paths exist for native and wasm32. Showcase dependencies
are also normal, target-unconditional declarations, although its application is
intended for wasm32 CSR. PixelProof is a native test-driver dependency in this
repo, not a shipped browser dependency; its dev declarations are not cfg-gated,
so do not interpret that usage boundary as a Cargo target exclusion.

### Upstream release check

Dates are UTC registry publication dates unless explicitly called changelog
dates. Read the published dependency metadata as well as release notes: a tag
may contain versions that were not published. None of these newer versions was
resolved into this worktree.

| Parent | Locked | Newest checked release | Maintenance result and source |
| --- | --- | --- | --- |
| leptos | 0.8.19 | 0.8.23, 2026-10-31 | Still directly requires paste 1.0. Macro diagnostics fixes are in the 0.8 line. [Release](https://github.com/leptos-rs/leptos/releases/tag/v0.8.23), [published dependencies](https://crates.io/api/v1/crates/leptos/0.8.23/dependencies). |
| leptos, next line | none | 0.9.0-rc2, 2026-12-04 | Still requires paste; macro diagnostics removal is carried forward. No stable 0.9 or any 0.10 in the returned release list. A major/pre-release move is unnecessary here. [Releases](https://github.com/leptos-rs/leptos/releases), [dependencies](https://crates.io/api/v1/crates/leptos/0.9.0-rc2/dependencies). |
| leptos_router | 0.8.13 | stable 0.8.17, 2026-10-05; prerelease 0.9.0-rc2, 2026-12-04 | Stable requires leptos ^0.8.22 and router_macro =0.8.7; still inherits paste. [0.8 release notes](https://github.com/leptos-rs/leptos/releases/tag/v0.8.22), [dependencies](https://crates.io/api/v1/crates/leptos_router/0.8.17/dependencies). |
| leptos_meta | 0.8.6 | stable 0.8.7, 2026-09-26; prerelease 0.9.0-rc2, 2026-12-04 | Requires leptos ^0.8.21, no independent paste/error2 implementation. [Release notes](https://github.com/leptos-rs/leptos/releases/tag/v0.8.21), [dependencies](https://crates.io/api/v1/crates/leptos_meta/0.8.7/dependencies). |
| leptos_icons | 0.7.1 | 0.7.1, 2026-01-04 | Already newest. Uses leptos >=0.8.3. The sparse index's optional paste declaration is under `cfg(any())`, hence never active; the actual path here is through Leptos. [Version history](https://docs.rs/crate/leptos_icons/0.7.1), [registry index](https://index.crates.io/le/pt/leptos_icons). No replacement changelog/PR found; attempted repository CHANGELOG.md returned 404. |
| leptos-use | 0.18.3 | 0.20.0, 2026-10-20 | 0.19.3 (2026-10-13) still uses paste and optional chrono. 0.20 splits into microcrates; umbrella still directly requires paste and enables chrono by default. Calendar can select Jiff, but we do not use calendar. [Changelog](https://github.com/Synphonyte/leptos-use/blob/main/CHANGELOG.md) dates 0.20 to 2026-10-19; [published dependencies](https://crates.io/api/v1/crates/leptos-use/0.20.0/dependencies). |
| image | 0.25.10 | 0.25.10, 2026-03-10 | Already newest. AVIF still selects ravif ^0.13, whose rav1e 0.8.1 uses paste. No image update alone solves this. [Release notes](https://github.com/image-rs/image/blob/v0.25.10/CHANGES.md), [published manifest](https://docs.rs/crate/image/0.25.10/source/Cargo.toml). |

Leptos is maintained by Greg Johnston and the leptos-rs contributors (MIT).
Leptos-Use is maintained by Synphonyte and contributors (MIT OR Apache-2.0).
Leptos-Icons lists Charles Edward Gagnon, Bruno De Simone, and Lukas Potthast
(MIT). image is maintained by the image-rs developers (MIT OR Apache-2.0).
Updating the wrapper crates does not independently replace their Leptos helpers.

## Chrono 0.4.44

### NEED

[RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
marks all versions unmaintained, with no patched version. This is runtime
date/time functionality, not just tooling:

```text
chrono v0.4.44
└── leptos-daisyui-rs v0.0.4
```

Root Cargo.toml declares a normal dependency with `serde` and `wasmbind`.
`GanttTask.start/end`, Gantt date/drag utilities and callbacks expose
`DateTime<Utc>`. `KanbanCard.due_date` and `with_due_date` expose `NaiveDate`,
and `created_at` exposes `DateTime<Utc>`. Defaults read `Utc::now()`;
Kanban overdue checks use `Local::now().date_naive()`.

Gantt computes grids, boundaries, durations, dependency lags, critical paths,
drag dates, today markers, and formatted labels. These APIs consume host-supplied
task/card dates and Serde input, potentially originating outside the application.
Chrono also reads the system/browser clock and local zone. Removing it without
replacement would remove working component behavior and break public APIs.

Full `rg -l '\bchrono\b' src demo tests crates xtask audit` inventory, relative
to `src/components/` unless otherwise shown:

```text
gantt/models.rs                         gantt/component.rs
gantt/drag.rs                           gantt/readonly.rs
gantt/dependency_validation.rs          gantt/a11y_tests.rs
gantt/readonly_tests.rs                  gantt/interactions/mod.rs
gantt/utils/date_utils.rs               gantt/utils/tree_utils.rs
gantt/utils/critical_path.rs            gantt/utils/dependency_graph.rs
gantt/timeline/scale.rs                 gantt/timeline/grid.rs
gantt/timeline/task_bar.rs              gantt/timeline/timeline_markers.rs
gantt/timeline/today_navigation.rs       kanban/types.rs
kanban/tests.rs                         demo/src/demos/gantt.rs
demo/Cargo.toml
```

No matches in tests/, crates/, xtask/, or audit/. Root Cargo.toml is an additional
manifest use outside that search. Tests embedded in Gantt modules are included.

Showcase reconstruction (all arrows normal, both target graphs):

```text
showcase -> chrono 0.4.44                         (Gantt fixture)
showcase -> leptos-daisyui-rs -> chrono 0.4.44      (public models)
showcase -> leptos-use 0.18.3 -> chrono 0.4.44      (default -> use_calendar)
```

Only `demo/src/core/layout.rs` imports a Leptos-Use API: `use_interval_fn`, for
the one-second time/memory status display. The published 0.18.3 manifest has
`use_calendar = ["dep:chrono"]` and `use_interval_fn = []`.
`default-features = false, features = ["use_interval_fn"]` removes that
unneeded Chrono edge, but leaves the direct library/demo edges and paste.
[Feature manifest](https://docs.rs/crate/leptos-use/0.18.3/source/Cargo.toml).

After the library migration, the showcase's Leptos-Use dependency does not keep
Chrono in Office merely because it is in this workspace's lockfile: consumers
do not inherit sibling showcase dependencies or the library's dev dependencies.
Office's own Leptos-Use/default features could still pull it. Office's graph was
not inspected here; check it at handoff. DB-layer Chrono belongs to 4iiz-conn,
not a second library migration owned by this repo.

### CHOICE

1. Do without unnecessary calendar support in the showcase; ultimately replace
   the umbrella dependency with its maintained interval microcrate (draft B).
   The library's date/time behavior itself is needed.
2. No newer Chrono fixes an all-version maintenance advisory. A newer
   Leptos-Use umbrella alone also does not remove it: 0.20 defaults to Chrono.
3. Use Jiff, as already decided. The current release checked is 1.1.1
   (2026-12-09), maintained by Andrew Gallant/BurntSushi, Unlicense OR MIT.
   Select and pin the migration baseline against the consumer MSRV, without
   reopening the replacement choice. [Registry](https://crates.io/api/v1/crates/jiff),
   [source and changelog](https://github.com/BurntSushi/jiff).
4. An internal Chrono copy is legally possible under MIT OR Apache-2.0,
   preserving notices, but not selected. The 0.4.44 published archive has 41
   `src/**/*.rs` files / 33,935 lines (including inline tests/docs), plus three
   `tests/**/*.rs` files / 290 lines. Calendar, timezone, platform and Serde
   maintenance is substantial and contradicts the existing Jiff direction.
   If forced into this fallback, this repo would own its UI integration and
   4iiz-conn its DB integration, with one shared maintenance source, not divergent
   copies. [Chrono source/licence](https://docs.rs/crate/chrono/0.4.44/source/).

Migration design: use `jiff::Timestamp` for UTC instants, `jiff::civil::Date`
for due dates, explicit UTC calendar conversion for Gantt boundaries, and
local-zone calendar dates for Kanban. Separate elapsed durations from calendar
spans; preserve existing lag, day rounding, and task-key millisecond behavior.
Audit every formerly Copy value, constructor error, supported date bound, leap
second, and serialized representation instead of mechanically renaming types.

Jiff's `js` feature supplies browser time and timezone access for
`wasm32-unknown-unknown`; without it current-time calls panic on that target.
Use `Timestamp::now()` as the UTC-now equivalent and preserve local-date
semantics separately. Jiff recommends enabling `js` at binary/test/benchmark
boundaries: enable it in the showcase and document Office's binary obligation,
including its relationship to the library's clock-reading defaults. Enable
Serde and verify wire compatibility explicitly.
[Jiff feature contract](https://docs.rs/jiff/1.1.1/jiff/#crate-features).

### WORK: draft A

- Title: Migrate public Gantt and Kanban dates from Chrono to Jiff with Office handoff
- Type: task. Priority: P2. Owner repo: leptos-daisyui-rs.
- Description: implement the existing Jiff decision across the complete inventory
  above, root/demo manifests, public signatures, examples, serializers and tests.
  Coordinate Office's re-vendor and compile migration; refer DB work to
  4iiz-conn. Several days of API/behavior work plus a consumer integration pass,
  not a small dependency substitution. Draft B removes the independent
  showcase utility edge.
- Acceptance criteria:
  - `cargo tree -i chrono -p leptos-daisyui-rs --target all -e normal,build`
    has no path (an absent-package diagnostic is also acceptable after lockfile
    pruning). No public signature or library source requires Chrono.
  - After A and B, the same query for `leptos-daisyui-showcase` has no path.
    Explain any unrelated remaining lockfile entries rather than hiding them.
  - Existing Gantt and Kanban native tests pass. Add round-trip compatibility
    fixtures for persisted cards/tasks, timezone-boundary overdue checks,
    month/year boundaries, negative lags and range errors. Preserve critical
    path, drag/resize, today navigation and task-key reactivity semantics.
  - In the release demo, `Timestamp::now()` works on wasm32 with `js`; Gantt
    today navigation and Kanban local-date overdue behavior work across a
    browser timezone change. Document UTC versus local behavior.
  - `cargo xtask verify`, `cargo xtask test-layout`, `cargo xtask test-style`,
    and the Kanban visual baseline lane (`cargo make test-visual`) pass.
    Existing Kanban checks include `kanban_layout_is_clean`,
    `kanban_style_is_within_ceiling`, and `kanban_default_matches_baseline`.
    Add a focused Gantt browser journey: no dedicated Gantt browser lane was
    found (the hostile Mermaid Gantt test is unrelated).
  - Deliver an Office handoff note with before/after public types, Serde
    compatibility, Jiff version/features, re-vendor revision, Office build
    result, and its own post-migration Chrono tree, separating 4iiz-conn paths.

## Paste 1.0.15

### NEED

[RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html)
reports the archived, unmaintained crate and suggests pastey and
with_builtin_macros. No direct source use of this crate is needed by our
components; it is identifier/token concatenation used by dependencies.

Shipped-library output, trimmed:

```text
paste v1.0.15 (proc-macro)
├── either_of v0.1.9
│   ├── leptos v0.8.19
│   │   ├── leptos-daisyui-rs v0.0.4
│   │   └── leptos_router v0.8.13
│   │       └── leptos-daisyui-rs v0.0.4
│   ├── leptos_router v0.8.13 (*)
│   └── tachys v0.2.15
├── leptos v0.8.19 (*)
├── reactive_graph v0.2.14
├── reactive_stores v0.4.3
└── tachys v0.2.15 (*)
```

All edges are normal; paste is a host proc-macro for both native and Wasm
targets. reactive_graph reaches Leptos, leptos_dom, leptos_router,
leptos_server, reactive_stores and tachys; reactive_stores reaches tachys;
tachys reaches Leptos, leptos_dom, leptos_router and leptos_server.

Additional combined dev-tree output, trimmed:

```text
paste v1.0.15 (proc-macro)
├── rav1e v0.8.1
│   └── ravif v0.13.0
│       └── image v0.25.10
│           └── pixelproof-compare v0.1.0
│               └── pixelproof-web v0.1.0
│                   ├── ldui-audit v0.1.0
│                   │   [dev-dependencies]
│                   │   └── leptos-daisyui-rs v0.0.4
│                   └── pixelproof-style-audit v0.1.0
│                       └── ldui-audit v0.1.0 (*)
│                   [dev-dependencies]
│                   └── leptos-daisyui-rs v0.0.4
│           [dev-dependencies]
│           └── leptos-daisyui-rs v0.0.4
```

The corresponding feature output establishes who enables AVIF:

```text
image v0.25.10
├── image feature "avif"
│   └── image feature "default-formats"
│       └── image feature "default"
│           └── pixelproof-compare v0.1.0
...
├── image feature "png"
│   [dev-dependencies]
│   └── leptos-daisyui-rs v0.0.4
```

Root `image` already uses `default-features = false, features = ["png"]` for
per-pixel PNG assertions. PixelProof's enabled defaults are additive; our local
declaration cannot subtract them. The source manifests confirm
`image/avif -> ravif -> rav1e -> paste`. In this lockfile av-scenechange 0.14.1
already uses pastey, so blaming av-scenechange would miss rav1e's remaining use.
The image feature change belongs to PixelProof, not a manifest edit here.

Showcase reconstruction: normal paths to paste through Leptos directly and
through the library, leptos_router, leptos_meta 0.8.6, leptos_icons 0.7.1 and
leptos-use 0.18.3. Leptos-Use also has its own unconditional paste dependency.
There is no inherited image/PixelProof dev path in a normal showcase build.

Paste itself runs only in the compiler and ships no runtime helper code.
It processes source tokens, not uploaded images or browser input; generated
code does ship. image/rav1e process image data in test tooling, which is a
separate runtime-data boundary from paste's compile-time maintenance risk.

### CHOICE

1. Remove unnecessary AVIF/default image formats in PixelProof's screenshot
   path (draft D), and remove the showcase's umbrella Leptos-Use (draft B).
   Disabling Leptos default features cannot remove its unconditional paste
   dependency. Removing Leptos itself is not viable for this component library.
2. No checked parent release completes removal: image and icons are already
   current, Leptos 0.8.23 and 0.9.0-rc2 still use paste, and Leptos-Use 0.20
   still uses it in the umbrella. A major upgrade is not the fix.
3. Choose pastey for the remaining Leptos-family uses, via an upstream change
   or a narrowly maintained 0.8 parent fork owned here (draft C).
   [pastey 0.2.4](https://crates.io/api/v1/crates/pastey), published 2026-12-25,
   is maintained at [as1100k/pastey](https://github.com/as1100k/pastey),
   MIT OR Apache-2.0. It is a continuation of paste with compatible macro
   intent; test expansions, diagnostics, hygiene, case conversion, MSRV and
   Wasm-host compilation rather than assuming compatibility from the name.
   [with_builtin_macros 0.1.0](https://crates.io/api/v1/crates/with_builtin_macros)
   (2024-04-10), Daniel Henry-Mantilla, Zlib OR MIT OR Apache-2.0, is the other
   advisory-listed option. Its eager expansion/concatenation interfaces entail
   more call-site changes; its older release date is not evidence of active
   maintenance today. Prefer the actively releasing pastey fork.
4. An internal copy of old paste is feasible but not selected: David Tolnay's
   1.0.15 source is MIT OR Apache-2.0, four Rust source files / 898 lines,
   19 Rust test files / 832 lines in the published archive. Preserve licence
   notices and compile-pass/compile-fail fixtures. This repo would own compiler
   compatibility, Unicode/hygiene tests and updates for all consumers; PixelProof
   should consume the shared solution only if codec removal is impossible.
   Copying unchanged source is not remediation, and keeping the same package
   name/version can still match the advisory. [Source](https://docs.rs/crate/paste/1.0.15/source/).

### Cargo patch identity

`[patch.crates-io] paste = { package = "pastey", ... }` does not redirect
existing dependencies on package `paste` to package `pastey`. The patch key is
an arbitrary unique label when `package` is present; the actual package name
is what Cargo patches. Patching a registry package with another version of the
same package from that same registry is also not the intended source override.
[Cargo reference](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html#using-patch-with-multiple-versions).

Valid choices are to change each parent's dependency declaration to
`paste = { package = "pastey", version = "0.2.4" }` (preserving the local
`paste::` spelling), or provide a real compatibility package named `paste`
from another source that satisfies the existing version requirements. The latter
adds owned compatibility machinery and advisory-name complications. Prefer
patching/forking the parents with the alias, not pretending a root patch renames
package identity. Workspace-root patches must also be applied in Office:
patches in a vendored dependency's Cargo.toml are ignored by the consuming root.
[Patch scope](https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html#the-patch-section).

### WORK: draft B (also covers the showcase Chrono edge)

- Title: Replace showcase Leptos-Use umbrella with the interval microcrate
- Type: task. Priority: P2. Owner repo: leptos-daisyui-rs.
- Description: use `leptos-use-interval-fn` 0.20.0 in
  `demo/src/core/layout.rs` and remove `leptos-use`. This selects only the timer
  we use. Its normal closure is interval-fn -> filters -> now -> Leptos, with
  default-struct-builder, send_wrapper and sendwrap-fn helpers; none adds its
  own Chrono or paste. Leptos's paste path remains draft C's responsibility.
  [Interval dependencies](https://crates.io/api/v1/crates/leptos-use-interval-fn/0.20.0/dependencies),
  [filters](https://crates.io/api/v1/crates/leptos-use-filters/0.20.0/dependencies),
  [now](https://crates.io/api/v1/crates/leptos-use-now/0.20.0/dependencies).
  A smaller intermediate feature-only change on 0.18.3 can remove calendar,
  but does not finish paste removal. Estimate: a small manifest/import change
  plus locked resolution and timer lifecycle/browser proof.
- Acceptance criteria:
  - Showcase normal tree has no `leptos-use` umbrella or calendar dependency;
    Chrono's only remaining showcase routes, until A lands, are its explicit
    Gantt dependency and the library. No paste edge outside Leptos remains.
  - Status time/memory updates once per second, degrades safely without Chrome
    memory data, stops on layout disposal, and remains frozen under
    `?pp-freeze=1`. Add/retain browser assertions for those behaviors.
  - Updated lockfile resolves with `--locked`; native and wasm gates and the
    showcase visual lane pass without deprecated-wrapper warnings.

### WORK: draft C

- Title: Replace paste across the shared Leptos 0.8 dependency family with pastey
- Type: task. Priority: P2. Owner repo: leptos-daisyui-rs; upstream target:
  leptos-rs/leptos PR. This repo owns the shared Leptos decision; Office and
  other repos follow its tested dependency set.
- Description: first apply draft E's 0.8 maintenance baseline. Replace active
  paste dependency declarations in leptos, either_of, reactive_graph,
  reactive_stores and tachys with the pastey alias. Submit the upstream change;
  if no released 0.8 fix is available, maintain a minimal, pinned parent fork
  owned here and supply all required root patch entries to Office. Do not wait
  indefinitely on an upstream release or only change the top-level leptos crate.
  Preserve MIT notices for copied parent sources. Estimate: several dependency
  manifests but a full framework/consumer regression pass; fork synchronization
  and macro hygiene are the principal ongoing costs.
- Acceptance criteria:
  - `cargo tree -i paste -p leptos-daisyui-rs --target all -e normal,build`
    has no path; repeat for native and wasm32 and in Office's root graph.
  - After B, showcase normal builds also have no paste path. After D, this
    workspace's combined dev graph has no paste path. Record separately which
    graph each change clears.
  - Macro expansion/compile-fail fixtures for identifier concatenation, casing,
    raw identifiers and hygiene pass; framework/component native and CSR tests
    pass, including the consumer's actual Leptos API use.
  - Root patches, source revision, licences, MSRV, fork maintenance location
    and update owner are documented in the re-vendor handoff. No unmaintained
    ignore is introduced to disguise a remaining old paste package.

### WORK: draft D

- Title: Remove AVIF-driven paste from PixelProof screenshot comparison dependencies
- Type: task. Priority: P2. Owner repo: PixelProof.
- Description: audit pixelproof-compare's supported input/output formats and
  callers; disable image defaults and explicitly enable the formats its
  screenshot contract requires (PNG is required here). Preserve any other
  documented format support explicitly. Remove AVIF encoding from the default
  screenshot path; if PixelProof actually needs AVIF, isolate it behind an
  opt-in codec boundary and replace that boundary's rav1e/paste dependency
  before claiming all-feature removal. No PixelProof files were inspected or
  edited directly here; Cargo's feature tree proves the enabling edge, not
  PixelProof's complete format contract. Estimate: small manifest change if
  PNG-only; additional codec work if AVIF is a supported product requirement.
- Acceptance criteria:
  - PixelProof's default screenshot comparison tree contains no rav1e or paste
    through image; image feature output no longer enables avif/default-formats
    for LDUI's native browser-test driver.
  - PNG decode/encode, dimensions, alpha, color comparison and baseline/diff
    output tests pass; all other documented supported formats remain covered.
  - In this repo's combined dev tree the `paste <- rav1e <- ravif <- image`
    route disappears after refreshing the sibling dependency/lockfile. Other
    Leptos routes remain explicitly owned by C, not counted as D's failure.
  - PixelProof documents the format contract and any optional AVIF feature;
    its all-feature maintenance status is stated separately and honestly.

## proc-macro-error2 2.0.1

### NEED

[RUSTSEC-2026-0173](https://rustsec.org/advisories/RUSTSEC-2026-0173.html)
marks this fork unmaintained; reverting to proc-macro-error would select another
unmaintained crate. The library needs macro error reporting, not this particular
helper. Successful library tree (trimmed):

```text
proc-macro-error2 v2.0.1
├── leptos_macro v0.8.16 (proc-macro)
│   └── leptos v0.8.19
│       ├── leptos-daisyui-rs v0.0.4
│       └── leptos_router v0.8.13
│           └── leptos-daisyui-rs v0.0.4
├── leptos_router_macro v0.8.6 (proc-macro)
│   └── leptos_router v0.8.13 (*)
├── reactive_stores_macro v0.4.2 (proc-macro)
│   └── reactive_stores v0.4.3
│       └── tachys v0.2.15
└── syn_derive v0.2.0 (proc-macro)
    └── rstml v0.12.1
        ├── leptos_hot_reload v0.8.6
        │   ├── leptos v0.8.19 (*)
        │   └── leptos_macro v0.8.16 (proc-macro) (*)
        └── leptos_macro v0.8.16 (proc-macro) (*)
```

tachys reaches Leptos directly and through leptos_dom, leptos_router and
leptos_server. All arrows are normal dependencies, applicable to native and
wasm32 builds. proc-macro-error2 is an ordinary helper library linked into
host proc-macros, with proc-macro-error-attr2 2.0.0 providing its attribute
macro. Calling it a Cargo build dependency would be inaccurate. In this graph
both run in the compiler only and ship no runtime helper code. Inputs are Rust
source tokens and diagnostic spans, not application/network/user data.

Showcase reconstruction adds its direct Leptos, router, meta, icons and
Leptos-Use paths to the same macro consumers. None requires a separate
runtime error2 integration. Tests compile those same macros; `-e dev` being
empty does not remove them from test compilation.

### CHOICE

1. Do without this helper by using upstream's existing syn diagnostics.
   The macros themselves cannot be disabled without losing Leptos APIs.
2. Choose a coordinated Leptos 0.8 update (draft E). Direct uses were removed
   by [PR 4862](https://github.com/leptos-rs/leptos/pull/4862), merged
   2026-09-25 and listed in the 0.8.21 release (2026-09-26). That alone left
   rstml -> syn_derive -> error2. [PR 4892](https://github.com/leptos-rs/leptos/pull/4892),
   merged 2026-09-30 and released in 0.8.22 (2026-10-05), upgrades rstml to
   0.13.1 to remove that residual path. Current 0.8.23 carries both changes;
   0.9.0-rc2 also carries them. The replacement is syn error accumulation in
   Leptos and proc-macro2-diagnostics in rstml, not manyhow in Leptos.
3. If custom macro work remains, the advisory's maintained alternatives are
   [manyhow 0.14.1](https://crates.io/api/v1/crates/manyhow) (2026-10-13,
   ModProg, MIT OR Apache-2.0) and
   [proc-macro2-diagnostics 0.11.0](https://crates.io/api/v1/crates/proc-macro2-diagnostics)
   (2026-09-26, Sergio Benitez, MIT/Apache-2.0). Neither is a package-name or
   API drop-in: port attribute entrypoints, abort/emit behavior, accumulated
   errors and spans and compare compile-fail diagnostics. The released upstream
   solution costs less than independently porting every parent to manyhow.
4. An internal error2 fork is possible under MIT OR Apache-2.0 but rejected
   in favor of released fixes. CreepySkeleton/GnomedDev's published 2.0.1
   package has seven Rust source files / 1,465 lines and 17 Rust test files /
   120 lines; attr2 adds three source files / 272 lines. Counts exclude
   non-Rust fixtures and include documentation/inline tests. Preserve all
   licences and expected-diagnostic fixtures, not just these Rust files.
   This repo would own host/compiler-version diagnostic compatibility and
   stable/nightly behavior across all Leptos consumers. Copying the unmaintained
   fork without an actual maintenance commitment is not the chosen solution.
   [Source/licence](https://docs.rs/crate/proc-macro-error2/2.0.1/source/).

Published metadata confirms leptos_macro 0.8.20, router_macro 0.8.7, and
reactive_stores_macro 0.4.4 have no error2 dependency; rstml 0.13.1 uses
derive-where and proc-macro2-diagnostics instead of syn_derive. Be careful:
the inspected v0.8.23 GitHub workspace manifest mentions stores_macro 0.4.5,
but that archive returned 404 and the registry's latest stable was 0.4.4.
Use published versions, not a guessed version copied from the repository tag.
[Published stores-macro metadata](https://crates.io/api/v1/crates/reactive_stores_macro/0.4.4/dependencies),
[rstml manifest](https://docs.rs/crate/rstml/0.13.1/source/Cargo.toml).

### WORK: draft E

- Title: Apply the shared Leptos 0.8 macro-maintenance update and prove error2 removal
- Type: task. Priority: P2. Owner repo: leptos-daisyui-rs.
- Description: adopt Leptos 0.8.23, router 0.8.17 and showcase meta 0.8.7,
  resolving the whole compatible macro/rstml/stores closure. In particular,
  do not leave the old exact macro pins or rstml 0.12.1 locked. Keep icons on
  its compatible 0.7.1 line and verify its broad Leptos requirement resolves
  to the intended single 0.8 family. No 0.9/0.10 migration is needed.
  Coordinate with ldui-el35: this is the maintenance-specific implementation
  specification for its version work, not a second competing version-upgrade
  ticket. Attach/reuse there if it already owns these exact updates; file only
  an uncovered scope after checking that bead. No Beads write was made here.
  Estimate: resolver/manifest work plus native, CSR, diagnostics and Office
  regression proof; no public component API redesign is intended.
- Acceptance criteria:
  - `cargo tree -i proc-macro-error2 -p leptos-daisyui-rs --target all -e normal,build`
    and the corresponding showcase and combined dev queries have no path.
    The old attr2 helper is absent too. Confirm native and wasm32 separately.
  - Cargo.lock consistently resolves with `--locked`, including test-mode/math
    and the consumer's supported Rust toolchain. No unmaintained suppression
    substitutes for graph removal.
  - `cargo xtask verify` passes its native, wasm, rustdoc and scoped gates;
    relevant release browser suites pass. Upstream macro compile-fail cases
    still produce useful spans and multiple errors; document any intentional
    diagnostic snapshot changes.
  - Office receives the tested version/patch set and re-vendor handoff. Its
    own tree has no error2 path through Leptos; any independent consumer
    dependency is identified explicitly. Other repos adopt this shared result.

## cargo deny check advisories (unmaintained = all)

There is no deny.toml in this worktree. Propose the following policy in a
separate gate/configuration change; do not silently install advisory ignores:

```toml
[advisories]
unmaintained = "all"
```

The [cargo-deny reference](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html#unmaintained)
states that `all` covers transitive crates too. With a current advisory database
and the current complete workspace graph, the scoped expected findings are:

| Package/advisory | Work covering removal |
| --- | --- |
| chrono 0.4.44 / RUSTSEC-2026-0543 | A for public/runtime and direct demo use; B for showcase calendar |
| paste 1.0.15 / RUSTSEC-2024-0436 | C for Leptos family; B for independent showcase umbrella; D for image/PixelProof |
| proc-macro-error2 2.0.1 / RUSTSEC-2026-0173 | E, coordinated with ldui-el35 |

This is an expectation for the three requested advisories, not a clean full
database scan or a claim that no other advisory exists. cargo-deny was not run.
Keep the wider versions-with-advisories inventory in ldui-el35. proc-macro-error-attr2
is removal work in E, not an invented fourth advisory ID.

## Owner question and verification limits

No keep-only owner decision is needed: each requested library has a workable
removal/replacement route above. The drafts are ready-to-file specifications,
not filed issues, approvals, or claims that the migrations have landed.

Network research succeeded using RustSec, Cargo's reference, crates.io metadata,
the sparse index, published crate archives and GitHub sources. The missing
cookie archive is an offline-cache limitation, not a network outage; no online
Cargo retry or lockfile rewrite was attempted. Some docs.rs/latest and
crates.io web-tool requests failed; alternate API/archive sources supplied the
facts. The leptos_icons API returned no usable version list; the sparse index
and versioned docs supplied its release/date. Its guessed CHANGELOG.md URL and
the stores_macro 0.4.5 archive returned 404. One read-only Python research query
hit a Windows output-encoding error while printing changelogs; a UTF-8 retry
retrieved them. No missing source was treated as evidence of a release/fix.

Unverified here: full showcase resolution, any new dependency solution's
compilation, Office's independent graph, PixelProof's complete format contract,
and future migration behavior. No tests were written or changed in this
documentation-only patch. The CI thread owns the subsequent `cargo xtask verify`
run. Source-size figures above were counted from published archives in memory;
they are maintenance-scope estimates, not executed test counts.
