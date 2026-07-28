// SPDX-License-Identifier: MIT

#![no_main]
#![no_std]

use core::panic::PanicInfo;
use vibe_rt::{Args, Env, entry, eprintln, getpid, getuid, write_all};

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
        b"uname" => uname(args),
        b"whoami" => whoami(),
        b"vibefetch" => vibefetch(),
        _ => {
            eprintln!("usage: vibe-coreutils <echo|true|false|uname|whoami|vibefetch> [arguments]");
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

fn uname(mut args: Args<'_>) -> i32 {
    match args.next() {
        None => vibe_rt::println!("Linux"),
        Some(b"-a") if args.next().is_none() => {
            vibe_rt::println!("Linux vibeOS 7.1.5 #1 x86_64 vibeOS")
        }
        _ => {
            eprintln!("usage: uname [-a]");
            return 2;
        }
    }
    0
}

fn whoami() -> i32 {
    print_user();
    vibe_rt::println!();
    0
}

fn vibefetch() -> i32 {
    vibe_rt::println!("\x1b[36m       /\\\x1b[0m    \x1b[1mvibeOS\x1b[0m");
    vibe_rt::println!("\x1b[36m      /  \\\x1b[0m   OS: vibeOS");
    vibe_rt::println!("\x1b[36m     / /\\ \\\x1b[0m  Kernel: Linux 7.1.5");
    vibe_rt::println!("\x1b[36m    / ____ \\\x1b[0m Arch: x86_64");
    vibe_rt::print!("\x1b[36m   /_/    \\_\\\x1b[0m User: ");
    print_user();
    vibe_rt::println!();
    vibe_rt::println!("                 Shell: vibe-sh 0.1");
    vibe_rt::println!("                 PID: {}", getpid());
    0
}

fn print_user() {
    let uid = getuid();
    if uid == 0 {
        vibe_rt::print!("root");
    } else {
        // ponytail: numeric fallback until vibeOS has a passwd database.
        vibe_rt::print!("{uid}");
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    eprintln!("vibe-coreutils panic: {info}");
    vibe_rt::exit(101)
}
