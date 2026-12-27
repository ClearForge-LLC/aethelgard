# AET-WO-5106: how to repeat the run without the engine

Each run happens inside the pinned image with no network. Renode runs directly; the engine's `simulate --platform` runs only as a load check in its own sandbox. Running Renode directly was accepted at 00:35Z: the engine can't boot an F405 ELF, because an F405 spec is refused at `validate` by design (`AET-WO-5105`).

## The inputs, on the host

Fetch the SVD once and check it (`INPUTS.md`):
```
mkdir -p /scratch/forge/aet-5106-runs/{inputs,w}
curl -fsSLo /scratch/forge/aet-5106-runs/inputs/STM32F40x.svd.gz https://dl.antmicro.com/projects/renode/svd/STM32F40x.svd.gz
echo "d71b3e11c870ec83346eb994e98a57c5eacdf0082d2949ed495d7a3828bf41ec  /scratch/forge/aet-5106-runs/inputs/STM32F40x.svd.gz" | sha256sum -c -
```

## The container, as run on Furnace

It runs under the suite lock, through `~/bin/capped-run` (16 GiB, swap 0, read back), with `--network none`. The worktree is mounted read-only at `/repo`, and `twin.sh` is this directory's script:
```
flock -o ~/.cache/aet-architect/full-suite.lock \
  nice -n 10 ~/bin/capped-run --mem 16G --tasks 8192 -- --rm --network none \
    -v <worktree>:/repo:ro -v /scratch/forge/aet-5106-runs/inputs:/inputs:ro -v /scratch/forge/aet-5106-runs/w:/w \
    -v <target dir>:/t -v <cargo home>:/ch -e CARGO_HOME=/ch -e CARGO_TARGET_DIR=/t -e CARGO_BUILD_JOBS=6 -e RUST_TEST_THREADS=6 \
    "$(tr -d '[:space:]' < container/IMAGE)" bash /repo/spike/5106/twin.sh
```
The CLI build in step `cli` is `--offline --locked`. A cargo home without the workspace's crates fails there, and the Renode steps after it don't need the CLI.

## Run 2

Before run 2, run 1's `/w/out` was renamed `/w/out-run1`. `twin2.sh` reuses run 1's CLI binary in `/t` and its `hello.elf` from `/w/out-run1`. The SVD is bind-mounted into the image's Renode tree. The command is run 1's, with these changes:
```
-v /scratch/forge/aet-5106-runs/inputs/STM32F40x.svd.gz:/opt/renode/platforms/cpus/STM32F40x.svd.gz:ro   (in place of the /inputs mount)
bash /repo/spike/5106/twin2.sh                                                                           (in place of twin.sh)
```

## The boot, the one command that matters

Inside the image, with `/w/stm32f4-offline-inputs.repl` copied from this directory, and `hello.elf` built from `spike/5103/hello/`:
```
rustc --edition 2021 --target thumbv7em-none-eabihf -C opt-level=s -C panic=abort -C link-arg=-Tlink.x -C link-arg=--nmagic --crate-type bin -o hello.elf hello.rs
renode --console --disable-xwt --plain -e "mach create; machine LoadPlatformDescription @/w/stm32f4-offline-inputs.repl; sysbus LoadELF @hello.elf; usart1 CreateFileBackend @uart.txt true; start; sleep 2; pause; quit"
```
`uart.txt` is the witness. Run with the stock `@platforms/cpus/stm32f4.repl` in place of the wrapper, the same command must fail to fetch the SVD: that is the control.
