# vibe-coreutils

Small, statically linked, libc-free Unix utilities for vibeOS.

The multicall binary provides `echo`, `true`, `false`, `uname`, `whoami`, and
the `vibefetch` system summary, plus `pwd`, `cat`, `ls`, `mkdir`, and `rm`.

```sh
cargo build --release
target/x86_64-unknown-linux-gnu/release/vibe-coreutils echo hello
```

MIT licensed.
