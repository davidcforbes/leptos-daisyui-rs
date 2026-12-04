# leptos-daisyui-rs roadmap

> **Status: APPROVED by the owner, 2026-12-03** (bead-blocks: drafted on "Draft a PROPOSED
> roadmap", approved on "Approve as written"). An explicit later owner ruling changes only the
> scope it names.

## What this crate is for

A type-safe Leptos 0.8 CSR wrapper over daisyUI 5, plus the custom app-shell, data, scheduling
and AI components that the firm's Leptos apps share (`CLAUDE.md`, "Project Overview"). It is an
internal fork, consumed by path or vendored, and never published (`CLAUDE.md`, "Publishing").

It has two faces with different futures:

| Face | Who uses it | Direction |
|---|---|---|
| `leptos-daisyui-rs` (Leptos components) | Leptos CSR apps | Maintained for the apps that stay on Leptos CSR; no new consumers expected |
| `crates/ldui-design` (Leptos-free tokens, variant enums, page-contract vocabulary) | 4iiz-kit (`Cargo.toml:58-61`, by git rev `b8c2064`) and this crate | The long-lived face: the design source for the server-rendered kit |

## Consumers (as of 2026-12-03)

| Consumer | How | Status | Source |
|---|---|---|---|
| 4iiz-Office | Vendored copy (`vendor/leptos-daisyui-rs`, about 50 surfaces) | **Primary live consumer**, Leptos/WASM-CSR satellites, re-vendored by its builder | Office `docs/testing/testing-strategy.md:17`; `op-zvy0t` (2026-11-14) |
| 4iiz-kit | `ldui-design` by git rev | Live; one `ldui-design` commit behind main | kit `Cargo.toml:61` |
| 4iiz-inventory | Path dependency (web shell and 10 satellites) | **Migrating off** to server-rendered 4iiz-kit (owner, 2026-10-19) | `bd_4iiz-inventory-2xxn` |
| 4iiz-msg | Path dependency (3 mini surfaces) | Unknown; last commit 2026-09-02 | `surfaces/*-mini/Cargo.toml` |
| EUC | Path dependency | Unknown; last commit 2026-07-17 | `EUC/Cargo.toml`, `frontend/Cargo.toml` |
| editmark | `editmark-leptos` crate | Unknown | `editmark-leptos/Cargo.toml` |
| 4iiz-etl | (none now) | Already moved to the kit | inventory `2xxn` cites etl's migration |
| 4iiz-People | (none) | Server-rendered; the first kit adopter | kit `docs/adoption.md` |

## Priorities, in order

1. **Keep `main` green and shippable.** `cargo xtask verify` passes on main with the current
   toolchain. A toolchain bump that reddens the gate (ldui-lnnj, clippy 1.100) is P1 for this
   repo, because every consumer fix waits behind it.
2. **Office's requests first.** A defect or a request filed by Office (or relayed from its
   sessions) outranks any work here that no consumer asked for. The fix is delivered as a pushed
   commit on fork main, with the hash and DOM delta handed to Office.
3. **Keep `ldui-design` Leptos-free and stable for the kit.** No Leptos, `web-sys` or `ui-tokens`
   dependency (`tests/leptos_free.rs`). A breaking change to it is announced to the kit with the
   new rev.
4. **Promote a pattern only when a live consumer re-implements it** (the framework-purity rule),
   and only for consumers that stay on Leptos.
5. **No new component families for apps that are leaving.** Work requested only by inventory's
   legacy Leptos UI goes to its kit port instead.

## Triggers to revisit

- **Office decides to move to the kit.** The Leptos face then enters maintenance (fixes only),
  and this roadmap is rewritten around `ldui-design`.
- **A consumer marked Unknown above is confirmed retired.** Drop it from the table and from the
  re-vendor or handoff routine.
- **Inventory's kit port finishes** (`bd_4iiz-inventory-2xxn` closes). Remove inventory from the
  consumers.

## Open questions for the owner

- Are 4iiz-msg, EUC and editmark-leptos still live consumers, or historical?
- Should the kit track `ldui-design` by a moving rev (re-pinned on each change) or by tagged
  releases?
