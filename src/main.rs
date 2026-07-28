// SPDX-License-Identifier: MIT

#![no_main]
#![no_std]

use core::ffi::CStr;
use core::panic::PanicInfo;
use vibe_rt::{
    Args, Env, Errno, Result, close, create_directory, current_dir, entry, eprintln, getpid,
    getuid, open_directory, open_read, read, read_directory, remove_file, write_all,
};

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
        b"pwd" => pwd(args),
        b"cat" => cat(args),
        b"ls" => ls(args),
        b"mkdir" => mkdir(args),
        b"rm" => rm(args),
        _ => {
            eprintln!(
                "usage: vibe-coreutils <echo|true|false|uname|whoami|vibefetch|pwd|cat|ls|mkdir|rm> [arguments]"
            );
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

fn pwd(mut args: Args<'_>) -> i32 {
    if args.next().is_some() {
        eprintln!("usage: pwd");
        return 2;
    }
    let mut path = [0_u8; 4096];
    match current_dir(&mut path) {
        Ok(path) => {
            let _ = write_all(1, path);
            vibe_rt::println!();
            0
        }
        Err(error) => {
            eprintln!("pwd: errno {}", error.0);
            1
        }
    }
}

fn cat(args: Args<'_>) -> i32 {
    let mut status = 0;
    let mut found = false;
    let mut path_storage = [0_u8; 4096];

    for argument in args {
        found = true;
        if argument == b"-" {
            status |= copy_to_stdout(0).is_err() as i32;
            continue;
        }
        let Some(path) = argument_path(argument, &mut path_storage) else {
            eprintln!("cat: path too long");
            status = 1;
            continue;
        };
        let file = match open_read(path) {
            Ok(file) => file,
            Err(error) => {
                eprintln!("cat: open failed: errno {}", error.0);
                status = 1;
                continue;
            }
        };
        if let Err(error) = copy_to_stdout(file as usize) {
            eprintln!("cat: read failed: errno {}", error.0);
            status = 1;
        }
        let _ = close(file);
    }

    if !found {
        status |= copy_to_stdout(0).is_err() as i32;
    }
    status
}

fn copy_to_stdout(fd: usize) -> Result<()> {
    let mut buffer = [0_u8; 4096];
    loop {
        match read(fd, &mut buffer)? {
            0 => return Ok(()),
            length => write_all(1, &buffer[..length])?,
        }
    }
}

fn ls(mut args: Args<'_>) -> i32 {
    let argument = args.next().unwrap_or(b".");
    if args.next().is_some() {
        eprintln!("usage: ls [DIRECTORY]");
        return 2;
    }
    let mut path_storage = [0_u8; 4096];
    let Some(path) = argument_path(argument, &mut path_storage) else {
        eprintln!("ls: path too long");
        return 1;
    };
    let directory = match open_directory(path) {
        Ok(directory) => directory,
        Err(error) => {
            eprintln!("ls: open failed: errno {}", error.0);
            return 1;
        }
    };

    let result = list_directory(directory);
    let _ = close(directory);
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("ls: read failed: errno {}", error.0);
            1
        }
    }
}

fn list_directory(directory: i32) -> Result<()> {
    let mut buffer = [0_u8; 4096];
    loop {
        let length = read_directory(directory, &mut buffer)?;
        if length == 0 {
            return Ok(());
        }
        let mut offset = 0;
        while offset < length {
            if length - offset < 20 {
                return Err(Errno(5));
            }
            let record_length =
                u16::from_ne_bytes([buffer[offset + 16], buffer[offset + 17]]) as usize;
            if record_length < 20 || record_length > length - offset {
                return Err(Errno(5));
            }
            let name = &buffer[offset + 19..offset + record_length];
            let name_length = name.iter().position(|byte| *byte == 0).ok_or(Errno(5))?;
            let name = &name[..name_length];
            if name != b"." && name != b".." {
                let _ = write_all(1, name);
                vibe_rt::println!();
            }
            offset += record_length;
        }
    }
}

fn argument_path<'a>(value: &[u8], storage: &'a mut [u8]) -> Option<&'a CStr> {
    if value.len() >= storage.len() {
        return None;
    }
    storage[..value.len()].copy_from_slice(value);
    storage[value.len()] = 0;
    CStr::from_bytes_with_nul(&storage[..=value.len()]).ok()
}

fn mkdir(args: Args<'_>) -> i32 {
    mutate_paths(args, "mkdir", create_directory)
}

fn rm(args: Args<'_>) -> i32 {
    mutate_paths(args, "rm", remove_file)
}

fn mutate_paths(args: Args<'_>, command: &str, action: fn(&CStr) -> Result<()>) -> i32 {
    let mut found = false;
    let mut status = 0;
    let mut storage = [0_u8; 4096];
    for argument in args {
        found = true;
        let Some(path) = argument_path(argument, &mut storage) else {
            eprintln!("{command}: path too long");
            status = 1;
            continue;
        };
        if let Err(error) = action(path) {
            eprintln!("{command}: errno {}", error.0);
            status = 1;
        }
    }
    if !found {
        eprintln!("usage: {command} PATH...");
        return 2;
    }
    status
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    eprintln!("vibe-coreutils panic: {info}");
    vibe_rt::exit(101)
}
