# vibe-coreutils

Small, statically linked, libc-free Unix utilities for vibeOS.

The first multicall binary provides `echo`, `true`, and `false`.

```sh
cargo build --release
target/x86_64-unknown-linux-gnu/release/vibe-coreutils echo hello
```

MIT licensed.
