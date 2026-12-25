#!/bin/bash
# AET-WO-4420 #514 image job (never committed): who self-updates rustup in the Dockerfile's step, and is the stable
# toolchain's components file's order stable? Fresh RUSTUP_HOME/CARGO_HOME per try, rustup-init 1.29.1 checked.
set -u
cd /cache/rp && rm -rf try* && curl -fsSLo rustup-init https://static.rust-lang.org/rustup/archive/1.29.1/x86_64-unknown-linux-gnu/rustup-init
echo "dda7234360b7f578ca8b0ddcb80145646fa61a67c1720a5abc7051b35c9fcb71  rustup-init" | sha256sum -c - >/dev/null || exit 3
chmod +x rustup-init
for i in 1 2 3; do
  export RUSTUP_HOME=/cache/rp/try$i/rustup CARGO_HOME=/cache/rp/try$i/cargo
  ./rustup-init -y --no-modify-path --profile minimal --default-toolchain 1.99.1 --component rustfmt,clippy --target thumbv7em-none-eabihf >try$i.log 2>&1
  echo "try $i (as the Dockerfile): rc=$? proxy $(sha256sum < $CARGO_HOME/bin/rustup | cut -c1-16) $($CARGO_HOME/bin/rustup --version 2>/dev/null) components $(sha256sum < $RUSTUP_HOME/toolchains/1.99.1-x86_64-unknown-linux-gnu/lib/rustlib/components | cut -c1-16): $(tr '\n' ' ' < $RUSTUP_HOME/toolchains/1.99.1-x86_64-unknown-linux-gnu/lib/rustlib/components)"
  grep -i 'self\|update' try$i.log | head -3
done
# Does a later `rustup toolchain install` (as kani setup does) self-update? On try1.
export RUSTUP_HOME=/cache/rp/try1/rustup CARGO_HOME=/cache/rp/try1/cargo
$CARGO_HOME/bin/rustup toolchain install --profile minimal 1.98.0 >try1-install.log 2>&1
echo "after toolchain install: proxy $(sha256sum < $CARGO_HOME/bin/rustup | cut -c1-16) $($CARGO_HOME/bin/rustup --version 2>/dev/null)"; grep -i 'self\|rustup' try1-install.log | head -3
