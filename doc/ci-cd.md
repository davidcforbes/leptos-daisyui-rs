# CI/CD — local-only, two-layer (xtask + cargo-make)

leptos-daisyui-rs's CI/CD runs **entirely locally**. There is no GitHub Actions,
no hosted CI. This follows the org guiding principle
(`~/.claude/rust-ci-cd-build-strategy.md`): all CI/CD is executed and controlled
locally, so the local runner **is** the pipeline. The model mirrors the sibling
Rust-DeskApp repo's `docs/ci-cd.md`, adapted for this repo's shape — a single
CSR library crate plus a separate demo crate, seven sibling path-deps, and
`publish = false`.

## Two layers, never conflated

| Layer | What | Where |
|---|---|---|
| **Orchestration** | the task list / entry points | [`Makefile.toml`](../Makefile.toml) (cargo-make) + the `cargo xtask` alias in [`.cargo/config.toml`](../.cargo/config.toml) |
| **Logic** | the actual checks (fmt scope, clippy/build/test scoping, advisory summary, version bump) | [`xtask/`](../xtask) — a zero-dependency Rust binary |

The orchestrator holds **no logic** — every task just calls `cargo xtask <sub>`.
`launcher.ps1`'s check/fix/verify entries route through the same tasks.

## Workspace shape

The repo is a Cargo **workspace** whose members are exactly the four crates it
owns:

```toml
# root Cargo.toml
[package]
name = "leptos-daisyui-rs"   # the library, also the workspace root
publish = false

[workspace]
members = [".", "xtask", "demo", "audit"]
resolver = "3"
```

- `.` — the `leptos-daisyui-rs` library (the product).
- `xtask` — the pipeline logic binary.
- `demo` — the `leptos-daisyui-showcase` CSR app (built for real via `trunk`).
- `audit` — `ldui-audit`, the visual-quality audit surface: the
  `pixelproof-style-audit` engine's rule model plus this library's daisyUI
  component-drift rules and `ui-tokens` profile defaults. A dev-dependency of
  the library's browser suites, and of consumer apps that audit their own
  screens.

The six sibling path-deps (`table-rs`, `ui-tokens`, `ai-chat-core`,
`editmark-core`, `pixelproof-web`,
`pixelproof-style-audit`) are **dependencies, not members** — they live outside
this repo under `C:\dev`.

Two workspace-wide commands turned out **not** to be safe here (verified
empirically when the workspace was created), so the gate scopes explicitly:

- **`cargo fmt --all` reaches into sibling repos** (e.g. `aws-update/...`, a
  transitive local path-dep) — 300+ diffs in code this repo doesn't own. So
  `fmt` is run **per-package** (`-p leptos-daisyui-rs -p leptos-daisyui-showcase
  -p xtask -p ldui-audit`), never `--all`. (Same hazard Rust-DeskApp's doc warns
  about.) Every member is named, so adding one means adding it here too.
- **`cargo clippy --workspace` fails on feature unification** — co-building the
  demo enables `leptos`'s `csr` feature on the library, surfacing csr-only lints
  in the lib that don't exist when it's built standalone (as `cargo test --lib`
  builds it). So `clippy` is run **per-crate** (lib, demo and audit separately).

## Running it

```bash
cargo xtask verify      # zero extra tooling — just the Rust toolchain
cargo make verify       # same thing via cargo-make (needs `cargo install cargo-make`)
```

Individual steps: `cargo xtask fmt-check | clippy | build | check-demo | test`
(or the matching `cargo make` tasks).

The gate is **advisory-first**: it runs every step even if an earlier one fails,
then prints a PASS/FAIL summary. The process exit code is the number of failed
steps (0 = all green), so a hook or script can gate on it.

## Compiler pin and the Windows `web-sys` compile failure

[`rust-toolchain.toml`](../rust-toolchain.toml) pins **current stable** (verified
at rustc 1.98.1) plus the `wasm32-unknown-unknown` target. rustup installs that
channel on the next `cargo` invocation.

On Windows, compiling `web-sys` with many features under `RUSTC_WRAPPER=sccache`
fails as `could not compile web-sys` with `os error 206` (filename too long).
sccache 0.17+ expands rustc `@argfile`s, so the feature `--cfg` list exceeds
CreateProcess's 32,767-character limit ([mozilla/sccache#2397](https://github.com/mozilla/sccache/issues/2397)).
Cargo itself already writes the argfile; rustc can read it. Cargo's own
`[env]` table cannot stop this — it applies to rustc *after* cargo has already
decided to prefix sccache. xtask, [`launcher.ps1`](../launcher.ps1), and
cargo-make therefore **unset** `RUSTC_WRAPPER` before spawning cargo. For a
raw `cargo check` in a shell that has sccache:

```powershell
$env:RUSTC_WRAPPER = $null
```

Remove those unsets when sccache forwards `@argfile`s without expanding them.

## The gate — `cargo xtask verify`

Each step is scoped per-crate; that scoping **is** the xtask's logic.

| Step | Command | Note |
|---|---|---|
| `tokens-fresh` | `cargo xtask gen-tokens --check` | Fails if `styles/tokens.css` or `crates/ldui-design/src/tokens/generated.rs` no longer matches what the `ui-tokens` crate produces — i.e. the desktop and web faces have silently forked. First because it is the cheapest and because a stale theme invalidates every downstream visual result. |
| `sibling-tokens` | `cargo xtask check-sibling-tokens` | Fails if `xtask/src/design_tokens.rs` (the generator of `ldui-design`'s token values; `src/tokens/preamble.rs` before ldui-3u3p) references a `ui_tokens` item that does not exist on `../Rust-DeskApp`'s **default** branch. See below — this is the one break no other step can see. |
| `fmt-check` | `cargo fmt -p leptos-daisyui-rs -p leptos-daisyui-showcase -p xtask -p ldui-audit -p ldui-design -- --check` | Per-package, **not `--all`** — `--all` reaches into sibling repos (see above). Every workspace member is named explicitly, so a new member has to be added here or it goes unformatted. |
| `clippy-lib` | `cargo clippy -p leptos-daisyui-rs --all-targets --features test-mode -- -D warnings` | Per-crate — **not `--workspace`**, which fails on csr feature unification (see above). Host target. `--features test-mode` because `src/test_mode.rs` is behind that feature and a default-feature clippy never lints it. |
| `clippy-demo` | `cargo clippy -p leptos-daisyui-showcase --all-targets -- -D warnings` | Same per-crate reason. |
| `clippy-audit` | `cargo clippy -p ldui-audit --all-targets -- -D warnings` | The visual-quality audit crate (`audit/`), which composes the `pixelproof-style-audit` engine with the daisyUI drift rules. |
| `clippy-design` | `cargo clippy -p ldui-design --all-targets -- -D warnings` | The Leptos-free design crate (`crates/ldui-design`: token emitters, component variant enums, page contracts). 4iiz-kit builds it alone, by git, so it has to lint clean without the library. |
| `clippy-xtask` | `cargo clippy -p xtask --all-targets -- -D warnings` | The gate must lint the crate that **is** the gate. Its absence let a `needless_borrows_for_generic_args` sit in `xtask/src/main.rs` from 2026-07-26 to 2026-08-10 while `verify` reported a clean 13/13 — `test-xtask` was running its tests all along, so only the lint was missing (ldui-mpm). |
| `build` | `cargo build -p leptos-daisyui-rs` | **Library only.** The CSR demo is not natively built here — a native `cargo build` of a wasm/CSR binary can link-fail on `web-sys` host stubs; the demo is *checked* instead (next row) and *really* built by `trunk` (see `verify-full`). |
| `check-demo` | `cargo check -p leptos-daisyui-showcase` | Fast native check of the demo — catches ~all compile breakage without npm/trunk. |
| `test-lib` | `cargo test -p leptos-daisyui-rs --lib --features test-mode` | The library unit suite. Non-`#[ignore]`d tests only. `--features test-mode` for the same reason as `clippy-lib`: without it the `test_mode` tests silently do not run, and that module is what the browser suites' freeze/oracle bridge is built on. |
| `test-xtask` | `cargo test -p xtask` | The xtask's own pure-function tests (SemVer bump, the sibling-token parser, the gate's own argument vectors). |
| `test-audit` | `cargo test -p ldui-audit --lib` | The audit crate's browser-free tests: the generated sweep JS (rule ids, the per-family cap, the percentage-radius conversion) and the drift/engine report merge. |
| `test-design` | `cargo test -p ldui-design` | The design crate's own tests: the moved style modules' unit tests, the dark palette's WCAG contrast checks, and `tests/leptos_free.rs`, which fails if the manifest gains a Leptos/browser dependency, `ui-tokens`, or a path dependency outside the crate. |
| `test-daisyui5` | `cargo test -p leptos-daisyui-rs --test no_dead_daisyui4_classes` | Source scan (no browser) guarding against `.form-control` / `.label-text` / `.label-text-alt` coming back — removed in daisyUI 5, so they are silently inert. |
| `test-svg-paint` | `cargo test -p leptos-daisyui-rs --test svg_paint_routing` | Source scan (no browser) over **all of `src/`**: no `fill=`/`stroke=`/`stop-color=`/`flood-color=`/`lighting-color=` may carry a custom property, and any non-literal value must be a `charts::paint` binding. `var()` substitution is not specified to run in a presentation attribute, so a token there degrades to `fill: black` or `stroke: none` **silently, with no console error**. It has to be its own step because `test-lib` runs unit tests only — an integration test not named here never runs in the gate at all. Scoped to `src/charts` originally, which is exactly how it read green over four live defects in `src/components/gantt/` (ldui-1g5, widened in ldui-xxc). |
| `test-ld-class-coverage` | `cargo test -p leptos-daisyui-rs --test ld_class_stylesheet_coverage` | Source scan (no browser): every literal `ld-*` class a component or demo page emits must be defined by a stylesheet this crate ships (`styles/tokens.css`, `ui_tokens_css()` or `ui_animations_css()`), and the type ramp must work from `styles/tokens.css` alone -- ldui-h7tw's defect class. Registered as its own step in ldui-n1iv: it had been referenced by comments as "the test that asserts it" while running in no lane at all, and failed locally on a stray literal the same day both gates read green. |
| `test-bare-buttons` | `cargo test -p leptos-daisyui-rs --test no_bare_library_buttons` | Source guard requiring library buttons to carry a framework interaction/style marker or an explicit allowance. |
| `test-web-sys-features` | `cargo test -p leptos-daisyui-rs --test web_sys_features_cover_usages` | Source scan (no browser) guarding every `web_sys::Type` / `web_sys::console` use in `src/` against a matching Cargo feature — missing features fail as `E0425`/`E0433` and look like "web-sys will not compile". |
| `test-demo-fixtures` | `cargo test -p leptos-daisyui-rs --test demo_shared_fixtures` | Source scan (no browser): the demo's badge, button and alert variant sections must render `ldui_design::fixtures`, the lists 4iiz-kit's gallery renders too (ldui-rz43). A hard-coded example renders the same markup as the fixture entry it replaced, so only the source can show the drift. Keeps its BREAKs as permanent negative-control tests. |

### Pattern-scoped verification

Opinionated patterns have a checked, fail-closed manifest in
`xtask/src/pattern_checks.rs`. For the client-snapshot list:

```bash
cargo xtask verify-pattern client-snapshot-list --inner
cargo xtask verify-pattern client-snapshot-list --browser

# Thin cargo-make aliases:
cargo make verify-client-snapshot-inner
cargo make verify-client-snapshot-browser
```

`--inner` runs only the page-contract/pattern unit tests and typed
`EntityTable` model/storage tests. `--browser` compiles and serves
`demo/client-snapshot-test-host.html`, whose dedicated binary links the one
pattern family under test rather than the full component catalog, then runs
`tests/entity_table_smoke.rs` and `tests/snapshot_table_smoke.rs` consecutively
against the same verified server. Unknown pattern names and lane flags exit 2;
there is no fallback to a broad suite.

The browser lane records
`target/pattern-checks/client-snapshot-list/browser.fingerprint` only after the
page host starts successfully. The manifest includes aggregate relevant-source
hashes, `Cargo.lock`, generated `styles/tokens.css`, Rust and Trunk versions,
and a command-version marker. A matching run explicitly reuses Cargo/Trunk
artifacts; a changed input delegates safe incremental invalidation to those
tools. The fingerprint is evidence and selection metadata, not a replacement
build cache or a bespoke pipeline runner.

The page-scoped journeys cover the semantic/responsive table contract, the
utility-plus-aligned controlled filter model, schema-projected explicit default
saves, reactive localized column semantics, generation-scoped row-action focus
recovery, local sort/page/column behavior, dataset-selector isolation, refresh
DOM retention, action isolation, and engine-driven style/layout checks at wide
and compact widths. They also prove the typed `SnapshotTablePage` slot order,
generation coherence, atomic replacement, and retained table-node identity;
the injected selector/filter marker swap is the ordering negative control.
The visual ratchet is zero for overlap, typography, shape,
grid, internal spacing, and component drift. Depth is exactly 5 for daisyUI's
`oklab()`/`oklch()` form-control shadows, an existing parser limitation; the
test declares the showcase's authored button shadows instead of spending
ceiling on known values. An inject/catch/remove negative control proves the
new style and layout rules are live.

### `cargo xtask check-sibling-tokens` — a path dep hides an unmerged branch

`ui-tokens` is a **path** dependency, so cargo resolves it to whatever
`../Rust-DeskApp` currently has *checked out*. An item that exists only on an
unmerged branch therefore compiles here perfectly, and every step above stays
green — while `main` is in fact unbuildable for anyone whose sibling sits on
its default branch. The failure surfaces only in a downstream consumer, where
it reads as that consumer's own fault.

That is not hypothetical: on 2026-07-29 `SPACE_HUGE`, `SPACE_XXXL`,
`LINE_DISPLAY` and the whole `stroke` module were branch-only, and it cost a
4iiz-office session hours of chasing a break that was never theirs.

The step resolves the sibling's default branch via `origin/HEAD` and asserts
every `ui_tokens` item the generator references exists *there*, ignoring the
working tree. It reports which branch each missing item was found on instead —
usually naming the branch that still needs merging. Two things it handles that
a naive grep would not: items reached through a module alias (`ty::LINE_DISPLAY`
never appears in a `use` line), and tokens merely *named in prose* by a doc
comment. If the sibling is absent, or has no `origin/HEAD`, the step **skips**
rather than fails, so clones without it (EUC, CI) still gate cleanly.

#### What this gate still cannot see: the sibling's *formatting*

`ui-tokens` is a path dependency, **not** a workspace member, so
`cargo fmt -p ui-tokens` fails here with "not a member of the workspace". The
per-package `fmt-check` above therefore cannot cover it — by construction, not
by omission. Nothing in this repo's gate will ever tell you that a change you
landed in the sibling is unformatted.

That bit on 2026-07-29. Two `ui-tokens` commits were cherry-picked onto
Rust-DeskApp `master` to unblock this repo; `cargo check --workspace` and the
sibling's tests were run, but not `cargo fmt`, and two unformatted array
literals in `spacing.rs` rode along. This repo stayed 10/10 green. The break
surfaced in **editmark**, whose `cargo fmt --all` *does* reach path deps —
`--all` means "all packages and their local path-based dependencies" — turning
its release gate red over a repo it never compiles. Fixed in Rust-DeskApp
`3804fdd`; editmark has since scoped its own `format` task to explicit `-p`
flags, which is the same workaround this repo uses.

**So: after landing anything in `../Rust-DeskApp/crates/ui-tokens`, run
`cargo fmt -p ui-tokens` in that repo.** No gate on this side will catch it,
and the repo that does catch it is one nobody thinks to look at.

### `cargo xtask gen-tokens` — the Tailwind theme is generated, not written

`styles/tokens.css` is **generated** from the `ui-tokens` crate and imported by
`demo/input.css`. Never hand-edit it; run `cargo xtask gen-tokens` and commit
the result. The gate's `tokens-fresh` step re-runs the generator with `--check`
and fails if the committed file differs.

Since ldui-3u3p the generator has a second output,
`crates/ldui-design/src/tokens/generated.rs`: the token values the
Leptos-free `ldui-design` crate's CSS emitters are built from, written as
Rust literals by `xtask/src/design_tokens.rs`. `ldui-design` is consumed by
git (4iiz-kit), where the `../Rust-DeskApp` path does not exist, so it cannot
depend on `ui-tokens`; the committed copy plus this drift check is what keeps
it in step. The same `tokens-fresh` step checks both files, and
`check-sibling-tokens` parses that generator, so the guard above still covers
every item the web face's runtime tokens are drawn from.

It emits the spacing base unit, the stroke family, radii, and the type ramp
with its grid-aligned line heights. Two deliberate choices, both load-bearing:

- **rem, not px.** The token crate stores DIPs because Direct2D has no rem. The
  generator converts to rem so the web keeps scaling with the user's browser
  font-size preference — emitting the raw DIPs as px would pin every gap and
  font size against that preference (WCAG 1.4.4). Only border widths stay px: a
  hairline must not grow with the type.
- **No named `--spacing-*` keys.** Tailwind resolves `max-w-*`/`w-*` against the
  `--spacing-*` namespace *before* `--container-*`, so adding a `--spacing-xs`
  key silently redefines `max-w-xs` from 20rem to 0.5rem. The numeric scale is
  already token-derived via `--spacing`; semantic aliases would buy nothing and
  cost a namespace collision. A unit test guards this.

The generated theme is behaviour-preserving by construction: compiling
`demo/input.css` with and without the import produces zero semantically
different theme values.

### `cargo xtask verify-full` — with the browser suites and the real wasm build

All browser-suite servers use release builds, including the page-scoped
client-snapshot host. Debug Wasm builds are not required for verification.

`verify-full` runs `verify`, then the client-snapshot and SnapshotTable
page-scoped browser lanes in release mode, then builds the full catalog once and
reuses that same verified server for the 69-check reactivity/DOM-oracle suite
(`test-reactivity`), layout audit (`test-layout`, below), style audit
(`test-style`, below), the focused `KeyedResultList` browser proof
(`test-keyed-result-list`, ldui-r1z), the focused `SectionHeading`
browser proof (`test-section-heading`, ldui-lwu), the focused
`SearchPickerDialog` browser proof (`test-search-picker-dialog`, ldui-i95p),
the focused `ServerDataTable` column-tools browser proof
(`test-server-table-column-tools`, ldui-9j16), and the focused `Collapse`
toggle-naming browser proof (`test-collapse-naming`, ldui-3k00: the internal
checkbox carries id/name and is named by its visible title, axe-clean), and
the focused `DataTable` column-track fit proof (`test-data-table-fit`,
ldui-qsqz: ten undeclared columns fit a 1280px container with auto tracks;
declared tracks that cannot fit scroll the wrapper instead of spilling), and
the focused `UploadFile`/`FileDropZone` proof (`test-upload-file`, ldui-1ff4:
caller-supplied Spanish strings render, a dropped PDF reaches `on_files` and
an off-list file `on_rejected`, the zone is one tab stop that opens the picker
on Enter/Space, axe-clean), and the focused `MessageViewer` proof
(`test-message-viewer`, ldui-mhur: WhatsApp and SMS/MMS chrome, the picture's
alt or "{channel} picture", the broken-picture tile, the language / picture /
template switches keeping focus, click-to-enlarge, the dialog opened from an
EntityTable eye action with focus kept inside and returned, axe light+dark,
no component drift).
The controlled Softphone lane (`test-softphone`, ldui-xmhn) verifies simulated
ClientCallWorkspace destination/contact-write guards, ambiguous dispatch,
stale acknowledgment, call-record keyboard interaction, required semantics,
save rejection and compact geometry (`ldui-i1ui`), as well as the existing
command acknowledgment, number selection, elapsed time and responsive controls.
Its Office adoption cases (`ldui-26tv`) cover contact target selection, blocked
mobile choices after writes, typed refusals, independent regeneration acceptance
and completion, stale context, structured guidance, measured talk time and
wide/mobile zero-ceiling visual audits. These remain in the same lane.
The supplementary HelpHint lane (`test-help-hint`, ldui-q25n) shares that
catalog host and covers disclosure semantics, pointer/keyboard/trusted-touch
interaction, independent instances, Escape isolation and listener cleanup.
The AI chat workspace has two lanes on that same catalog host. `test-ai-chat`
(ldui-iilm) drives the showcase document over the seeded in-memory fixture:
engine selection, the settings rows each provider actually supports, turn
lifecycle and terminal outcomes, the truncated and cancel-with-partial cases,
and the transcript's role hooks. `test-ai-chat-knowledge` drives the knowledge
fixture: corpus scope and query mode, ingest phases, the grounded and
not-found postures with their citations, recall ranking and receipts, and the
guardrail refusals. Its fixture documents are held away from live mode by a
unit sweep — a lane-driven source that so much as names the live module fails,
because a browser lane must never be one button-press from a real server.
That catalog server is the real `wasm32-unknown-unknown` release build, so a
second standalone `trunk build --release` would only repeat the same pipeline
and is intentionally absent. It is a **separate task**, not part of the
default gate, because it needs `npm` + `trunk` + `tailwindcss` + Chrome
installed and takes minutes — keeping `verify` fast and zero-tooling. Run
`verify-full` before a release or when touching wasm-only / CSS-affecting
code.

The page-scoped host and catalog are two distinct HTML/Wasm targets and therefore
require two server builds. Consecutive suites for the same target share one
server. In measured warm runs, Cargo's catalog compile was under one second but
Trunk's Wasm optimization took roughly two minutes per invocation; sharing the
catalog server across consecutive catalog suites avoids repeating that
optimization for each test executable. `full_steps()` is the source of truth
for page-scoped and catalog suite membership and grouping.

### Gate cadence during a live Beads drain

`cargo xtask verify` is the 20-step native gate listed in the table above.
`cargo xtask verify-full` adds every registered browser lane. Report its actual
summary count; `full_steps()` in `xtask/src/main.rs` defines membership, and a
remembered total can drift when a lane is added.
Say which command is running before starting it; "the verification gate" is
ambiguous because the two commands have materially different cost and coverage.

Use this cadence when working through an issue queue:

1. While an issue is active, run the narrowest test or pattern lane that proves
   the changed behavior. This keeps the red/green loop short.
2. When a fresh queue inventory appears empty, run the broad gate required for
   the final candidate tree: `verify` for native-only work, or `verify-full`
   when browser/Wasm/CSS behavior changed or release-level evidence is required.
3. Immediately after any long gate, and again before landing, run
   `bd ready --json` plus `bd list --status open --json`, `in_progress`, and
   `blocked`. `bd ready` is only the runnable subset, and every result is a
   snapshot; audits can add work while the gate is running.
4. If late-arriving work changes the candidate tree, run its focused checks and
   then repeat the affected final gate. A previous pass describes the previous
   tree, not the one being shipped.

For prose-only documentation changes after a successful gate, check the diff,
links, command names and any edited skill instead of rebuilding the application.
Record the original tested commit explicitly. This does not cover source,
rustdoc/doctest, dependency, generated-asset or build-configuration changes.

### Long-run evidence and stalled-process checks

Before a long run, state the exact command, candidate commit, scope and log
location. Capture the native exit code immediately when the command ends and
record it with elapsed time in the log; a successful wrapper or output filter
is not the gate's exit status. Preserve the actual summary, not remembered
counts. See the [integrated gate evidence](verification/help-hint-2026-09-10.md)
for a completed run; its duration is historical evidence, not a timeout target.

When output pauses, identify the current phase and inspect log modification
time plus the owned child process's CPU-time change across observations. A
quiet release optimizer and a browser assertion/teardown hang need different
diagnoses. Wall-clock age alone proves neither progress nor a stall. Report
which phase is active and what evidence has changed; do not start a competing
build against the same assets to check whether the first one is alive.

The advisory gate continues after failures. If a known native failure makes a
run unsuitable as final evidence, it can be stopped before expensive browser
work after verifying the exact owned PID and process tree. Preserve the failed
log, fix and rerun the focused failure, then run the required final gate on the
corrected candidate. Never terminate all Cargo, Trunk or Chrome processes by
name. At exit, verify owned hosts stopped and preserve maintained verification
records before archiving only the session's scratch logs.

## Testing policy — screenshot vs. no-screenshot

The dividing line for what may run in an automated gate is **screenshot vs. no
screenshot**, not headed-vs-headless (the same rule Rust-DeskApp uses). Which
non-screenshot lane runs by default is a separate tooling-cost decision:

- **No screenshot → eligible for an automated gate.** Two suites qualify:
  - The library's `cargo test --lib` suite is pure logic (enum/`as_str`
    mappings, layout/date math, pagination windowing, class building, queue
    behavior) and runs headlessly in `verify`.
  - The **69-check reactivity/DOM-oracle** suite
    (`tests/reactivity_smoke.rs`) drives real
    CDP input at the demo app and asserts internal Leptos state through the
    `window.__APP_DEBUG__` oracle — no pixels, so it is deterministic across
    machines. It runs only when explicitly requested through
    `cargo xtask test-reactivity` or `verify-full`; it is not part of ordinary
    `verify` rebuilds. It lands in `verify-full` rather than `verify` because it
    needs npm/trunk/Chrome and a wasm build; `verify` stays zero-tooling.
- **Screenshot / live-browser → manual.** The screenshot suite
  (`tests/visual_smoke.rs`, baselines under `tests/visual/baselines`) is
  `#[ignore]`d and run on demand via `cargo make test-visual`
  (`scripts/test-visual.ps1`: idempotent `npm install`, `trunk serve` on :3010,
  run the ignored tests, tear down; refresh baselines with
  `VISUAL_TEST_MODE=capture`). SSIM/baseline comparisons are DPI/monitor-specific
  and stay out of every gate. Ad-hoc visual checks also use the `run` /
  `visual-ui-testing` flow against a live `trunk serve` + Chrome DevTools MCP.

#### Recapturing baselines is a claim, not a refresh

`VISUAL_TEST_MODE=capture` overwrites the committed PNGs with whatever is on
screen — which asserts that what is on screen is *correct*. Blessing a
rendering blind also destroys the suite's ability to ever report it, because
the broken state becomes the reference.

This is not hypothetical. On 2026-07-27 all nine baselines failed (SSIM
0.69–0.96 against a 0.98 threshold) after three weeks of unrelated work, and
comparing one render against its baseline is what surfaced `ldui-1n3` — a real
regression where daisyUI's menu-item grid had unstacked every sidebar group
title. A straight recapture would have made it permanent and invisible.

The procedure that worked, and the one to repeat:

1. Run in compare mode and read the SSIM per page.
2. **Fix what the diffs reveal first.** Fixing `ldui-1n3` alone took the
   failures from 9 to 5 — four pages needed no recapture at all.
3. Eyeball each remaining render *against its baseline* and classify every
   difference as intended or regression. An 0.88 on a page that recently
   gained features is exactly as likely to be a broken table as a better one.
4. Capture all baselines in **one run**, so the set is mutually consistent —
   one browser, one build — rather than mixed vintages.
5. Re-run in compare mode to confirm the new set actually passes.

Because the suite is `#[ignore]`d and out of every gate, drift accumulates
silently until someone asks. Run it at feature boundaries; a failure then
means something, where a quarterly run just means "lots changed".

### `cargo xtask test-reactivity` — the self-spawning subset

This is the independently selectable 69-check lane. Run it when reactivity,
browser interaction, or localized state behavior needs proof; an ordinary
native rebuild does not invoke it implicitly.

The step owns the whole server lifecycle in Rust (logic in the xtask; the
PowerShell script stays the manual/screenshot path):

1. `npm install` in `demo/` if `demo/node_modules` is missing (Trunk's Tailwind
   pre-build hook needs it).
2. Reserve a **free port from the OS** (bind `127.0.0.1:0`, read it back, release
   it) and `trunk serve --release=true` on it. Each invocation gets its own port rather than
   contending on the shared `:3010` — the shared-port flake documented in
   Rust-DeskApp's `doc/ci-cd.md`.
3. Poll the served HTML and its hashed `output-*.css` until the HTML references
   the requested Wasm binary and the CSS carries the current build's unique
   stamp. A plain `200` is insufficient: Trunk can bind its port and serve a
   previous target from `dist/` while the new pipeline is still running.
   60-minute build/readiness budget; aborts early if the `trunk` child exits.
   This bounds compilation and Wasm optimization, not an ordinary health probe.
4. Run `cargo test -p leptos-daisyui-rs --test reactivity_smoke -- --ignored
   --test-threads=1` with `VISUAL_TEST_BASE_URL` pointed at that port.
   `--test-threads=1` because each test drives its own headless Chrome loading
   the catalog Wasm; parallel instances starve each other past the mount-wait
   budget.
5. Kill the `trunk` process tree on drop (`taskkill /T /F` on Windows — Trunk
   spawns cargo/wasm-bindgen children).

The xtask browser gates always own this server. They intentionally ignore a
caller-supplied `VISUAL_TEST_BASE_URL`, because an external server cannot prove
that it serves the requested page-vs-catalog Wasm target or the stylesheet
generated for the current source. Direct invocation of an ignored browser test
may still use that variable for interactive diagnosis; it is not a verification
gate.

When these catalog suites are adjacent inside `verify-full`, steps 1-3 and 5
wrap the entire catalog group once. Reactivity, layout, style, and the focused
component suites in `full_steps()` all use the same current release server.
Their standalone subcommands continue to own an isolated server so they remain
independently reproducible.

The suite keeps its `#[ignore]` attributes (the gate passes `--ignored`
explicitly) so that a bare `cargo test` with no server running still passes.
`#[ignore]` here means "needs a server", not "is manual".

### The stylesheet freshness guard — why a green audit now means something

Every browser suite audits **computed styles**, so all of them are worthless if
the stylesheet the browser loaded is not the stylesheet the repo currently
describes. That was not hypothetical: a `CssSyntaxError` in `demo/input.css`
made `tailwindcss` exit non-zero, **trunk swallowed its `pre_build` hook's
failure**, kept serving the *previous* `output.css`, and both audit suites
passed against it — `test-style` 7/7 and `test-layout` 9/9, exit 0. Every
ceiling and ratchet in the visual-quality system was measuring whatever CSS last
succeeded (ldui-hun). `verify` cannot see it either: it runs `cargo check` and
never invokes trunk.

Checking tailwind's exit code is not sufficient, because `dist/` also goes stale
for reasons tailwind never sees — a concurrent session's `trunk build` rewriting
`demo/dist` underneath a running suite failed nine layout tests on pages it
never touched. So the guard is the general one:

1. Trunk's `pre_build` hook runs [`demo/build-css.mjs`](../demo/build-css.mjs)
   instead of `npx tailwindcss` directly. On success it appends a **run-unique
   marker** to `output.css` and records it in `demo/.ldui-css-stamp`
   (gitignored, like `output.css`); on failure it records `fail` there and
   leaves `output.css` alone, so the evidence survives even though trunk
   discards the exit code.
2. `run_browser_suite`'s `DemoServer::start` runs the same script itself before
   spawning trunk, so a broken stylesheet fails the step in seconds rather than
   after an eight-minute wasm build.
3. Before launching any test, `DemoServer::start` fetches the served HTML and
   hashed stylesheet and requires both the requested Wasm binary and current CSS
   marker. This rejects an old `dist/` even when it already answers `200`.
4. `common::harness_at` — the single funnel `style_audit_smoke`,
   `layout_audit_smoke`, `visual_smoke` and `reactivity_smoke` all navigate
   through — asserts **per navigation** that the CSS the page loaded carries the
   current marker, and refuses to audit otherwise. Per navigation, not once per
   process, so a rebuild *during* a suite is caught too.

The marker is an unmatchable id rule (`#ldui-css-stamp-<token> { … }`), not a
comment: comments do not appear in the CSSOM (so verifying one would need a
network fetch) and are stripped by the CSS minifier in release builds. Nothing
in the demo carries that id, so the rule matches no element and cannot perturb a
computed style — confirmed empirically by both suites' zero-slack ceilings and
by `report_layout_backlog` returning identical per-page counts with and without
it.

Failure names the stylesheet build (`STYLESHEET BUILD FAILED` /
`STALE STYLESHEET`) rather than surfacing as a ceiling breach or a mount
timeout, which is where this defect used to send the reader.

### `cargo xtask test-layout` — the spacing/overlap audit

Same server lifecycle as `test-reactivity` (both go through
`run_browser_suite`), running `tests/layout_audit_smoke.rs`. This is the
article's manual "10-minute spacing audit" made permanent — three checks swept
over the rendered DOM via `getBoundingClientRect`:

1. **Overlap** — no two visible in-flow siblings may intersect. **Hard failure,
   no tolerance.** This is the regression test for the whole class of bug where
   a component grows and its neighbour does not move.
2. **Grid** — vertical gaps between stacked siblings must land on the canonical
   scale.
3. **Internal ≤ external** — a container's padding must not exceed the gap to
   its siblings, or the containers visually merge.

Checks 2 and 3 are **ratcheted, not zeroed**: each page carries a committed
ceiling in `PAGES`, and a ceiling may only be lowered. A rendered gap is the sum
of margins, line boxes, borders and daisyUI's own internal padding, much of
which this library does not control — zeroing that on day one is not
achievable, but letting it grow silently is what this stops.

Exempt from comparison, mirroring the desktop contract: invisible or zero-area
elements, out-of-flow elements (an overlay is *supposed* to cover its siblings),
inline boxes, and anything inside an open dialog/dropdown/modal. Full
containment is skipped rather than reported — that is nesting, not collision.

`cargo xtask test-layout` runs it, and it is a step of `verify-full`.

`/components/ai-chat` and `/components/ai-chat-es` joined `PAGES` under
ldui-iilm.11 with **every ratcheted family committed at zero**. That is not a
claim the pages are clean: a ceiling is MEASURED, and a plausible-looking
number written before the lane ever ran would absorb whatever the first sweep
finds, which is the one thing a ratchet exists to prevent. The measurement
pass replaces each zero with the real count and the justification it needs.
The ES route is a page in its own right, not a rendering of the EN one —
localized copy changes line counts, and that is where a layout regression
hides.

Its profile must declare the showcase's intentional button shadows, just as
`tests/style_audit_smoke.rs` does. The engine collects all enabled families
even when this suite asserts only layout. Omitting those declarations can
fill the 200-entry DEPTH cap on a page with many controls and make the report
truncated before layout counts can be trusted. Keep the two exact shadow
layers aligned with `demo/input.css`; preserve `assert_not_truncated`, the
overlap hard failure, and all grid/internal ceilings. The
[2026-09-09 recovery record](verification/server-table-footer-2026-09-09.md)
documents this failure and its verified correction (`ldui-y80u`).

`sweep_detects_injected_violations` is a **negative control**: it injects a
deliberate 20px overlap and a 7px off-grid gap, asserts both are caught, then
removes them and asserts the counts return to baseline. A detector that reports
zero because it is broken is worse than no detector, because it reads as
evidence.

> Unlike the desktop half, this one measures rather than declares. The desktop
> suite carries a caveat that a semantic rect is a *declaration*, so a clean
> sweep there is only a ratchet against new declared-box collisions.
> `getBoundingClientRect` is a real post-layout measurement, so that caveat does
> not transfer: an overlap reported here is an overlap that really renders.

### `cargo xtask test-style` — the typography/shape/depth + drift audit

Same server lifecycle again (`run_browser_suite`), running
`tests/style_audit_smoke.rs`. `test-layout`'s sibling: the *same* engine sweep
(`ldui_audit::audit_page`) under a fuller profile, reading the families that
suite ignores.

- **typography** — computed `font-family` off the profile's declared family
  (i.e. a silent font fallback), and font sizes off `ui_tokens`' type ramp.
- **shape** — `border-radius` outside the declared radius set.
- **depth** — `box-shadow` outside `ui_tokens::elevation`, compared per
  component with epsilons rather than as strings.
- **component-drift** — the four daisyUI heuristics that are *not* in the
  engine because the engine knows no framework: a raw `<button>` without
  `.btn`, a raw `<table>` without `.table`, a pill-shaped text chip without
  `.badge`, and a text input with no `fieldset`/wrapping `label`/`label[for]`.
  They come from a second small in-page sweep (`audit/src/drift.js`) merged
  into the same report.

The profile is `ldui_audit::from_ui_tokens`, whose defaults are derived from
the shared token crate at compile time, with the font family read from the
running demo (`common::body_font_family`) rather than named — a family that is
merely *declared* proves nothing about what is serving.

**Ceilings are ratcheted per page and per family** in the suite's `PAGES`
table, exactly like `test-layout`: a ceiling may be lowered freely, and raising
one needs a reason in the commit message. daisyUI's own defaults report
non-zero typography and depth out of the box — that is the baseline the ratchet
tracks, not a blocker. Overlap is never ratcheted: gating goes through
`ldui_audit::verify`, which rejects a ceiling entry for it as a
misconfiguration.

Two things the suite asserts beyond the ceilings:

- **Truncation is a failure.** The engine caps each family at 200 violations
  and sets `AuditReport::truncated`, which makes the counts a floor rather than
  a total. Without an explicit assertion, a family saturated at the cap sits
  under any ceiling above it forever and every further regression passes while
  the report reads clean. Both audit suites call
  `common::assert_not_truncated`.
- **A negative control** (`sweep_detects_injected_style_and_drift_violations`)
  injects one deliberate violation per family, asserts each is caught, removes
  them, and asserts every count returns to baseline — including the drift rules,
  so a merge that silently dropped them cannot read as a clean page.

`report_style_backlog` is the reporting-only pass the committed ceilings are
filled from; run it explicitly after a deliberate change.

The two AI chat workspace routes are listed here with the same zeros and for
the same reason as in `test-layout`, and their GRID/INTERNAL entries must be
kept in step with that suite's ceilings for the same page once both are
measured.

The rulebook — what each family means, the defect patterns behind them, and how
to fix rather than ratchet — is `doc/visual-quality/`.

## Versioning — the automated bump

Version bumping is release logic, so it lives in the xtask. The **level is a
human call** — we do *not* infer it from commit messages.

```bash
cargo xtask bump patch --dry-run   # preview
cargo xtask bump minor             # apply
# or via cargo-make:
cargo make bump-patch | bump-minor | bump-major
```

SemVer policy (`MAJOR.MINOR.PATCH`):

| Level | When | Effect |
|---|---|---|
| **patch** | bug fixes / corrections, no new functionality | `x.y.Z+1` |
| **minor** | new functionality / features | `x.Y+1.0` |
| **major** | large-scale refactors / generational upgrades | `X+1.0.0` |

`bump` rewrites **only** the `[package] version` of the `leptos-daisyui-rs`
library (not the demo's version, not a dependency's `version`, not `xtask`). The
SemVer arithmetic and the section-aware `Cargo.toml` rewrite are pure,
unit-tested functions (`bump_version`, `set_package_version` in
`xtask/src/main.rs`) — they run under `cargo xtask test`. After a bump: review,
`cargo build` to refresh `Cargo.lock`, commit, then tag `vX.Y.Z`.

Note this crate is `publish = false` and consumed purely by path (sibling repos
ignore its version), so the bump exists for tag/changelog discipline, not for
any consumer-visible effect.

## Opt-in pre-push hook

[`.githooks/pre-push`](../.githooks/pre-push) runs `cargo xtask verify`; that
quality-check portion reports failures without blocking the push. The same
file also contains a managed Beads hook whose failure can block the push.
Set `LDUI_PREPUSH_SKIP_VERIFY=1` to skip the local `cargo xtask verify` when the
gate for the pushed commit runs on a build server instead (the beadloop does
this: it gates on office-builder and compiles nothing on the PC). The variable
skips only the advisory check, never the gate that a landing requires.
Enable per clone:

```bash
git config core.hooksPath .githooks
```

The active `core.hooksPath` selects the hook directory; `.githooks/` also
contains managed Beads commit/checkout/merge hooks. Inspect the active hooks
before landing when a session prohibits Beads Git/GitHub operations.

Under that explicit restriction, create and verify an empty temporary hooks
directory, then pass `git -c core.hooksPath=<absolute-empty-directory>` on each
affected ordinary Git commit, pull/rebase and push command. This avoids the
prohibited Beads operations without rewriting persistent configuration. Run
the applicable project checks explicitly, verify the remote branch equals
local HEAD, and verify persistent `core.hooksPath` is unchanged afterward.
This is a policy-specific isolation procedure, not a general test bypass.

## Idempotency / resumability

Every gate step is read-only and re-runnable, so re-running `cargo xtask verify`
after a failure simply re-checks everything — resumability is inherent. `bump` is
the only mutating step; it is guarded by `--dry-run` and rewrites deterministic,
unit-tested output. This repo has **no sign / package / publish flow**
(`publish = false`), so there is no mutating release step that would need an
explicit check-before-do guard. If one is ever added, guard it with an
idempotency check (per the guiding-principle doc) rather than building a
checkpoint engine.

## Disk: `target/` has no upper bound unless you give it one

Cargo never garbage-collects `target/`. On 2026-09-19 this repo's had reached
**200.77 GB** across 83,541 files, and none of it was stale — every artifact in
`deps/` was under 14 days old, 67 GB of it written in the preceding two days.
The shape of this repo is what drives it: a 120-component library, ~3500 tests
and ~20 browser-suite binaries, each compiled for **two** targets (native and
`wasm32-unknown-unknown`).

Two settings now cap the growth, both chosen so the gate is unaffected:

- **`[profile.dev] debug = "line-tables-only"`** (root `Cargo.toml`). `.o` was
  103.78 GB and `.pdb` 16.57 GB of that total. Line tables keep file/line
  numbers in panic backtraces — which is what a gate failure is actually read
  from — and drop only the variable-level info a step debugger wants. Override
  on the command line for a session that genuinely needs one.
- **Wasm incremental off**, in three places so every route behaves the same:
  `demo/.cargo/config.toml` (trunk runs cargo with `demo/` as its cwd, so a bare
  `cd demo && trunk serve` reads it), `CARGO_INCREMENTAL=0` on xtask's trunk
  child, and the same on the `clippy-lib-wasm` step. That one cache was
  35.75 GB, for rebuilds Trunk's `../src` watch invalidates wholesale anyway.

**`cargo xtask clean-cache`** reclaims the regenerable caches — both
`incremental/` dirs, `target/doc`, `target/rust-analyzer` — and reports what it
freed. It deliberately leaves `deps/` alone, so the dependency graph stays warm
and the next build is not cold; a test asserts no path containing `deps` can be
added to its list. Use `cargo clean` when the disk matters more than the
rebuild.

⚠️ **Do not delete inside `target/` while rust-analyzer or a build is live.**
Windows puts a deleted-but-still-open directory into *delete pending*: the name
survives, every create under it fails, and cargo reports it as
`could not execute process rustc … (never executed) / The directory name is
invalid. (os error 267)`. A cold `verify` immediately after such a cleanup
failed 7/20 steps that way — 22 spawn failures, zero real errors — and the
identical run on a settled tree was 20/20. The tell is that the failures land on
*third-party* crates and carry no lint, type or assertion output. Re-run rather
than investigate, exactly as with the stylesheet-stamp guard.

## Why no hosted CI

Per the org mandate, CI/CD is local-only: the siblings this repo path-depends on
already sit alongside it under `C:\dev`, so a hosted runner would have to
check out seven sibling repos via PATs to reproduce what a local `cargo xtask
verify` does for free. The local runner is the source of truth; the optional
pre-push hook is the only automation surface, and it is advisory.

**`.github/` is deliberately empty and must stay that way.** The fork carried
two workflows inherited from upstream until 2026-09-19: `rust.yml` (a `cargo
clippy`/`cargo test` job that could never resolve this repo's eight sibling
path-deps) and `depoly.yml`, a push-to-`main` job that built the demo and
deployed it to **upstream's Vercel project** with `VERCEL_TOKEN`/`VERCEL_ORG_ID`
/`VERCEL_PROJECT_ID` secrets this fork never held. Neither had ever run — the
fork's Actions gate was never enabled, which is the only reason a push to `main`
never attempted a third-party deploy. Both files were deleted along with
`demo/vercel.json` and its `copy-file` link in `demo/index.html`. Vercel was
never an authorized deployment target for this repo: it builds for local use
only. Do not re-add hosted CI or any hosting-provider config when merging from
upstream (see `UPSTREAM_CONTRIBUTIONS.md`, which already lists upstream's
CI/deploy commits as deliberately skipped).
