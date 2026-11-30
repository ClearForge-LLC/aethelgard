# `debug = "line-tables-only"`, measured (stage 1)

2026-11-30 17:42Z, Furnace, the pinned tools image (`5072d92f…`), `CARGO_BUILD_JOBS=6`, each a clean target directory, the build `ci/shard.sh build_all` runs (`cargo test --workspace --locked --features aethelgard-cli/with-tools --no-run`, then the bridge), `CARGO_HOME` inside the target as `ci.yml` sets it. Tree: `e4b32485`, the second with `[profile.dev] debug = "line-tables-only"` appended (not committed).

| | default (`debug = 2`) | `line-tables-only` | change |
|---|---|---|---|
| clean build, `Finished test profile` | 1 min 51 s | 1 min 21 s | −27 % (one run each, host load 9 and 6) |
| `target/` | 27 GB | 13 GB | −52 % |
| `target/debug/deps` | 20 GB | 7.4 GB | −63 % |
| `board_tier2` test binary | 204 MB | 75 MB | −63 % |
| `shard.sh pack`'s archive (tar, `zstd -3`) | 4.01 GB | 1.55 GB | −61 % |
| pack on Furnace (zstd -T6) | 11.9 s | 5.0 s | |
| unpack stream on Furnace | 11.8 s | 4.4 s | |

Every one of CI's 20 tools shards downloads and unpacks that archive (setup 142–459 s per shard over main's last three runs, `ci/summary.md`); `tools-build` uploads it once. What a test asserts does not depend on DWARF; a panic's backtrace keeps file and line. The before/after test outcomes are part of the build stage.
