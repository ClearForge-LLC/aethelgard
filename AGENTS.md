# AGENTS.md: how to work in this repository

This is the entry point for every agent and every person, whatever tool you run (`CLAUDE.md` and `GEMINI.md` point here). It points; the documents below define.

Read, in this order, before changing anything:

1. `README.md`: what this is and whether it works yet.
2. `docs/handoff.md`: the state of the work now. What is running, what is next, and what is open.
3. `docs/process.md`: how work is done here, the same in all three ClearForge projects: roles, work orders, stops and rulings, the adversarial and reduction passes, FEEDBACK, review and merge, CI, credentials, and the lessons that cost us.
4. `docs/northstar.md`: why it exists, and the invariants `INV-01` through `INV-08`. Cite them by number; never restate them.
5. `docs/architecture.md`: the shape, the rulings `RUL-01` onward with their reasons, and the open questions.
6. `docs/roadmap.md`: the order things are built in, each phase's exit gate (§4, §5), what merged and what is running (§5), and the backlog with its owners (§7.1).
7. Your work order, `docs/work-orders/AET-WO-PSNN[a].md`. It cites the slice of the above it touches.

Rules that hold in every work order:

- **Rust for everything** in this repository (`RUL-12`): Python only as the named CI and container helpers that `RUL-12` lists, and no `unsafe` in any workspace crate.
- **Malformed input is refused, never defaulted** (`INV-06`). `aethelgard validate` and every later subcommand refuse it with a JSON error and a nonzero exit.
- **Shared specification types live only in `crates/aethelgard-ir`** (`RUL-01`, `RUL-16`; they serve `INV-01`).
- **A published crate never reaches outside itself.** No `include_str!` or `include_bytes!` of a repository file from `src/`; tests that read one live in `tests/`, read it at run time, and are excluded from the package (`AET-WO-4423` F44).
- **Protected:** the steering documents, `README.md`, `LICENSE-*` and `docs/inputs/**`. Findings about them go in your FEEDBACK, never in a feature branch.
- **Gates before any PR:** run `bash ci/prepush.sh` on Furnace, from the repository root. It runs, in order:
  - it takes `flock -o ~/.cache/aet-architect/full-suite.lock` itself;
  - on the host, the route guard and the `ci/test-*.sh` fixtures;
  - in the pinned image: fmt, clippy, the shard plan, and `cargo test --locked -p <pkg> --test <target>` for each `ci/tools-only.tsv` target in a crate the change touches or that depends on one (an `eda` change runs the cli's);
  - then `bash ci/gates.sh run` on the host.

  CI runs the rest, packaging included, before anything merges. A whole-workspace `cargo test` is for cross-cutting changes only. Wrap any other heavy test run in `flock -o` on the same lock: plain `flock` leaks the lock's descriptor, and `adversarial_1300` then refuses.
- **Close every work order** with the adversarial pass, the reduction pass, `docs/work-orders/<id>.FEEDBACK.md`, and one PR left unmerged. The builder never merges.
- **On Furnace:** no `sudo`, no system packages, no credentials anywhere. Push with `gh-write`.
