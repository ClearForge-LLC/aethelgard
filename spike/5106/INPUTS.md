# AET-WO-5106: every input, by sha256

Nothing below is fetched at run time. Each was fetched once into user space on Furnace, outside the repository, and is mounted read-only into the run. None is committed.

| Input | Source | sha256 | Kept on Furnace |
|---|---|---|---|
| `STM32F40x.svd.gz`, the SVD the stock `stm32f4.repl` names | https://dl.antmicro.com/projects/renode/svd/STM32F40x.svd.gz, fetched 2026-12-26 23:53Z: 74,195 bytes, `Last-Modified: Sat, 20 Jan 2024 21:17:19 GMT`, `ETag: "121d3-60f671f2795c0"`. It is a gzip of CMSIS-SVD `STM32F40x` version 1.5 | `d71b3e11c870ec83346eb994e98a57c5eacdf0082d2949ed495d7a3828bf41ec` | `/scratch/forge/aet-5106-runs/inputs/` |
| The stock platform, `platforms/cpus/stm32f4.repl` | the pinned image's Renode tree, and `renode` at `f1dd1b4af7838b45a925c17603cdfed0a583844a` (the tarball `container/Dockerfile:24` pins, sha256 `8106ab990a8c2ec8c832e58c6c51ea37e8b199eb0574e5c834c84cde23160285`, checked) | `a78bb20f3e594fffa9aec25d2ee85a7b165e8a381c603303ee237e7ce67d1194`, the same in both | in the image |
| Renode's source, read for step 0 | `renode` as above; `renode-infrastructure` at `cd4b002aac2398994c4a61a34a8b31b5700facf2` (tarball sha256 `83e6af97c9911e089cf914cccf89334de7f711f3a8d8c16977c045f5311c6fa8`, checked against `container/Dockerfile:29`) | as named | `/scratch/forge/aet-5106-runs/src/` |
| The image | `container/IMAGE` | `ghcr.io/clearforge-llc/aethelgard-tools@sha256:8fa6db49…`, as `container/IMAGE` gives in full | |
| The firmware | `spike/5103/hello/hello.rs` and `link.x`, built in the run with the image's `rustc` | in `RESULTS.md` | |

**The wrapper platforms** (`stm32f4-offline-*.repl`, in this directory, our own files) `using` the stock platform and replace its `sysbus` `init:`. They repeat its other three lines verbatim, and point `ApplySVD` at the local file:
- `-inputs`: at `/inputs`, the read-only mount;
- `-beside`: a copy beside the wrappers, in case the engine's sandbox reads only there;
- `-tree` (run 2): `/opt/renode/platforms/cpus/STM32F40x.svd.gz`, the same file bind-mounted read-only into the image's tree at run time;
- `-nosvd` (run 2): no `ApplySVD`.

Their comments cite the stock init as lines 391-397; it is 393-398 (`RESULTS.md`).

**If the image should carry the SVD**, that is a tools-image change through `RUL-15`, a named follow-up (FEEDBACK), not made here.
