# Beads plan: leptos-daisyui-rs, 2026-12-03

Research only. Nothing in the tracker, the loop or any sibling repo was changed.

## Scope, inventory and sources

| Item | Value |
|---|---|
| Repo | `C:\dev\leptos-daisyui-rs`, bd 1.3.2, db `.beads\dolt`, prefix `ldui` |
| Capture | 2026-12-03T20:24:38Z; `bd list` live (exit 0), closed since 2026-11-03T20:24:41Z (exit 0), `bd export --include-infra` (503 issues) |
| Live | **2**: ldui-uevn (bug, in_progress), ldui-lnnj (task, in_progress). No open, blocked, deferred, gate or decision beads |
| Closed in 30 days | 4: ldui-xo8p, ldui-kq3w, ldui-fa0q, ldui-kcs7 |
| Snapshot totals | 499 closed, 2 in_progress; the IDs match the live list. Completeness: **complete** for this tracker |
| Checkout | main `3e7b1f5`, clean, equal to `origin/main` (ls-remote) |
| Held claims | Both beads are held by `beadloop` (lane notes 2026-12-01 20:50Z and 2026-12-02 10:39Z), state `ci_pending`, last comment 2026-12-03T18:05Z |

Sources read:

| ID | Source | Status |
|---|---|---|
| S1 | `CLAUDE.md` (product role, gate, framework-purity rule, publishing) | operating instructions + standing product statements |
| S2 | `doc/README.md`, `doc/plans/` index | read; **no vision, roadmap or goals document exists in this repo** (filename search `*roadmap*/*vision*/*strategy*/*goals*/*PRD*`, none found) |
| S3 | Live trackers of 15 consumers and siblings (4iiz-Office, People, kit, EUC, teammate, wiki, inventory, Rust-DeskApp, PixelProof, LLM-Wiki, 4iiz-loop, sun, editmark, Users, ai), searched for `leptos-daisyui`/`ldui` | read (all 15 exited 0) |
| S4 | 4iiz-inventory `bd_4iiz-inventory-2xxn` (owner 2026-10-19: move inventory's web UI off ldui onto server-rendered 4iiz-kit) | approved, inventory scope only |
| S5 | 4iiz-Office `docs/testing/testing-strategy.md:17` ("Office is Leptos/WASM-CSR satellites"), `op-zvy0t` (closed 2026-11-14) | read |
| S6 | 4iiz-loop `fleet.toml:542-545` (ldui entry), `README.md:105-109`, `runs/20261203-135854/codex-leptos-daisyui-rs.jsonl`, `%TEMP%\ldui-ci-20261203-135854-ci1\*.json/.log` | read |

Not searched: the office-perf tracker (memory's parked `vir8`/`8ub0`), Confluence, meeting transcripts.

## Vision and priorities

No approved roadmap exists for this crate. The working product statements are in S1:
- **G1:** serve the consumer apps as a path or vendored dependency, with Office as the main live consumer (S1 "Publishing", S5).
- **G2:** promote generic patterns that host apps hand-roll (S1 "Framework-purity rule").
- **G3:** keep `crates/ldui-design` Leptos-free for 4iiz-kit (S1 "Core Structure").
- **E1 (enabling):** `cargo xtask verify` is green on main (S1 "Local CI gate (the primary check)").

## Goal coverage

| ID | Goal | Done condition | Evidence | Live bead | State | First missing hop |
|---|---|---|---|---|---|---|
| G1 | Consumers unblocked | No open upstream request in a consumer tracker | S3: 0 live consumer beads cite ldui except inventory's migration away (S4). Office adopted AiAssistantDialog (`op-zvy0t`, closed, production 2026-11-14) | — | delivered (at capture) | — |
| G1a | Tabs render as distinct buttons (owner report 2026-12-01) | uevn's CHECK/BREAK | Lane commit `3e2f16d` (+267/-63, 31 unit tests) is unlanded | ldui-uevn | covered by live work, **stuck** | CI never settles (see Chains) |
| G2 | Generic patterns promoted | — | Nothing is pending in any tracker | — | delivered (at capture) | — |
| G3 | ldui-design Leptos-free | `tests/leptos_free.rs` | Not re-run in this review | — | unresolved (not re-verified) | — |
| E1 | Gate green on main | verify passes on main | **Red.** clippy fails on `src/widgets/log_viewer.rs:119` (`needless_bool`) under rustc/clippy 1.100.0 (2026-11-09); the file is unchanged since 7c8fed0 (2026-09-21), so the new toolchain caused it. CI card, batch ci-20261202-011347 | ldui-lnnj (fix `2367037`, unlanded) | covered by live work, **stuck** | Same CI loop |

## Reverse mapping

| Bead | Goal | Classification | Disposition |
|---|---|---|---|
| ldui-lnnj | E1 | on-vision, **the capability gate**: every session's verify is red until it lands | Retitle. Land it alone ahead of uevn (D1) |
| ldui-uevn | G1a | on-vision | Keep. Land it once CI can settle (D2) |

There is no drift, adoption chasing or duplication. The backlog is two beads, and both are legitimate. The problem is that neither can land.

## Missing and drift

**Finding F1: the bead-loop CI for this repo cannot settle, so the owner has answered 6 CI cards in 2 days to no effect.** On 2026-12-02 and 03 the owner chose "Look at the CI branch" or "Rerun with a 60-minute cap" six times (comments on both beads). Evidence from batch ci-20261203-135854:
- Every batch runs in a **new worktree with a cold `target/`**. Cold `verify` timed out at its 3,600 s cap (`verify.json`: `timed_out: true, 3606.7s`) while still compiling. Its first two compile steps alone took 15m52s and 10m55s (`verify.log:367,590`).
- `test-reactivity` spent about 35 minutes on the release showcase build plus wasm-opt (agent messages).
- The Codex turn is **cut off at exactly 7,200 s** (`turn/completed status: interrupted, durationMs 7200420`, 15:55Z to 17:55Z). The CI turn timeout is twice the command cap (`tests/test_ci_timeout.py:59`), and the ldui entry sets no `ci_command_timeout_minutes` or `env` (`fleet.toml:544-545`), unlike repos with long gates (`fleet.toml:409,561`: 180 and 240).
- The `test-reactivity` "failure" (`couldn't find file audit\src\lib.rs`, exit at 18:09Z) came **after** the 17:55Z cutoff. It is a teardown artifact (the worktree was being removed under a running build), not a defect.
- With 60 minutes per command and 4 serial cold commands (verify plus 3 browser lanes), the gate needs about 3 to 4 hours. A 60-minute cap cannot pass, so "rerun" repeats the same outcome.

**Finding F2: three orphaned partial CI directories** (`leptos-daisyui-rs.beadloop-20261202-152847-ci1`, `-20261203-021349-ci1`, `-20261203-135854-ci1`). Each has a `target/` but no `.git`, and none is registered as a worktree. This is disk waste from the same teardown.

**Finding F3: the two fixes are batched together.** lnnj is a one-file, native-only lint fix (52+/12-). It waits on uevn's three browser lanes because the loop stacks every `ci_pending` lane into one gate (`README.md:106`).

**Finding F4 (strategic, no action implied):** consumers are leaving the CSR crate for 4iiz-kit. Inventory decided this on 2026-10-19 (S4) and etl had already moved. Office stays on Leptos CSR (S5). With no roadmap for ldui, nobody can say which consumers it is still built for.

Proposed mutations (each needs approval):

| Bead | Field | Current | Proposed | Reason |
|---|---|---|---|---|
| ldui-lnnj | title | "Follow-up from CI batch ci-20261202-011347 (ldui-uevn): file a separate bead for the log_viewer.rs needless_bool lint" | "log_viewer.rs:119 needless_bool fails clippy 1.100: main's verify is red" | The title describes the filing, not the work |
| ldui-lnnj | acceptance | (none) | "CHECK: `cargo clippy -p leptos-daisyui-rs --all-targets --features test-mode,math -- -D warnings` and clippy-lib-wasm and clippy-demo pass on main. BREAK: restore the `if … {return false;} true` shape and clippy-lib fails." | It has no acceptance today |

## Deliverable chains

| Goal | Hop | System | Owner | Status | First missing link |
|---|---|---|---|---|---|
| E1/G1a | lane fix | beadloop lane worktree | beadloop | done (`2367037`, `3e2f16d`) | — |
| E1/G1a | integration gate | beadloop `ci-1` worktree, Codex turn | 4iiz-loop config (fleet.toml) | **fails structurally** (F1) | a warm target dir and/or a cap that fits a cold gate |
| E1/G1a | merge to main, push to origin | loop | beadloop | not reached | blocked by the gate |
| G1a | Office re-vendor | Office builder | 4iiz-office | not reached | the push |

## Proposed order

1. **D3 first.** Fix the CI configuration (4iiz-loop's call), because every later hop waits on it.
2. **D1.** Land lnnj alone, since it reopens the gate for every session.
3. **D2.** Land uevn.

lnnj does not block uevn in the code. They are ordered only because lnnj makes main's gate green.

## Owner decisions

- **D1:** apply the lnnj retitle and acceptance above, and let lnnj land on its own with the native gate only (`cargo xtask verify`, no browser lanes). The alternative is to land `2367037` by hand from this session after a local verify.
- **D2:** keep uevn in the loop and land it after D3, or take it out of the loop and run its three browser lanes here in one warm target (about 8 minutes per lane, S1).
- **D3 (4iiz-loop's repo, proposal only):** give the ldui fleet entry `env = { CARGO_TARGET_DIR = '<persistent dir>' }` so every batch reuses one warm target, and `ci_command_timeout_minutes = 120` so the turn gets 240. Until then, stop answering "Rerun with a 60-minute cap": by F1 it cannot pass.
- **D4:** remove the three orphaned `*-ci1` directories (F2). These are the owner's or the loop's to remove; this review deleted nothing.
- **D5 (optional):** write a short ldui roadmap naming its consumers (Office, EUC, Rust-DeskApp web faces), the ldui-design-to-kit contract, and what happens as apps move to the kit (F4).

Hand-off: D1, D2 and D5 go to bead-blocks. D3 goes to the 4iiz-loop session as a proposal; it does not decide that repo's priorities.

## Owner answers (bead-blocks, 2026-12-03)

| Item | Answer | Applied |
|---|---|---|
| lnnj + uevn (D1, D2) | "Finish both here" | Released from beadloop, labelled `held-by:ldui-session`, cherry-picked as 40f3c6c and 61e89e6, gate run locally |
| Loop config (D3) | "Message 4iiz-loop", then (no live session) "File a 4iiz-loop bead" | `loop-79e` filed and read back |
| Orphaned CI dirs (D4) | "Delete the three dirs" | Deleted; `Test-Path` false for all three |
| Roadmap (D5) | "Draft a PROPOSED roadmap", then "Approve as written" | `doc/roadmap.md` APPROVED, linked from `CLAUDE.md` |
