// SPDX-License-Identifier: MIT

#![no_main]
#![no_std]

use core::panic::PanicInfo;
use vibe_rt::{Args, Env, entry, eprintln, write_all};

entry!(main);

fn main(mut args: Args<'_>, _env: Env<'_>) -> i32 {
    let program = args.next().unwrap_or(b"vibe-coreutils");
    let mut command = basename(program);
    if command == b"vibe-coreutils" {
        command = args.next().unwrap_or(b"");
    }

    match command {
        b"echo" => echo(args),
        b"true" => 0,
        b"false" => 1,
        _ => {
            eprintln!("usage: vibe-coreutils <echo|true|false> [arguments]");
            2
        }
    }
}

fn basename(path: &[u8]) -> &[u8] {
    path.rsplit(|byte| *byte == b'/').next().unwrap_or(path)
}

fn echo(args: Args<'_>) -> i32 {
    for (index, argument) in args.enumerate() {
        if index != 0 {
            let _ = write_all(1, b" ");
        }
        let _ = write_all(1, argument);
    }
    vibe_rt::println!();
    0
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    eprintln!("vibe-coreutils panic: {info}");
    vibe_rt::exit(101)
}
