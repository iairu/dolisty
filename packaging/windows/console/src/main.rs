//! dolisty.com: the console front for dolisty.exe.
//!
//! dolisty.exe is a windowed program, so PowerShell and cmd start it and
//! return to the prompt at once: the output of `dolisty list` lands after
//! the prompt, and scripts cannot read it or its exit code. Windows looks
//! for `.com` before `.exe` (PATHEXT), so `dolisty` in a terminal runs
//! this small console program instead. It starts dolisty.exe from the same
//! folder with the same arguments, passes standard input, output and error
//! through, waits, and exits with its exit code. With no arguments (open
//! the window) or a `dolisty:` link it starts the window and returns.
//!
//! DOLISTY_CONSOLE tells dolisty.exe that its standard handles are already
//! connected, so it does not borrow the terminal's console itself.

use std::io::{Read, Write};
use std::process::{Command, ExitCode, Stdio};

fn main() -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(me) => me.with_file_name(if cfg!(windows) {
            "dolisty.exe"
        } else {
            "dolisty"
        }),
        Err(e) => {
            eprintln!("dolisty: {e}");
            return ExitCode::from(1);
        }
    };
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let window = args.first().is_none_or(|a| {
        a.to_string_lossy()
            .to_ascii_lowercase()
            .starts_with("dolisty:")
    });
    let mut command = Command::new(&exe);
    command.args(&args).env("DOLISTY_CONSOLE", "1");
    if window {
        return match command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("dolisty: could not start {}: {e}", exe.display());
                ExitCode::from(1)
            }
        };
    }
    let mut child = match command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("dolisty: could not start {}: {e}", exe.display());
            return ExitCode::from(1);
        }
    };
    // Standard input is passed on as it comes (`dolisty mcp` talks over it);
    // the thread is left behind, blocked on a read, when the child exits.
    if let Some(mut to_child) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = pump(&mut std::io::stdin().lock(), &mut to_child);
        });
    }
    let out = child
        .stdout
        .take()
        .map(|mut from| std::thread::spawn(move || pump(&mut from, &mut std::io::stdout().lock())));
    let err = child
        .stderr
        .take()
        .map(|mut from| std::thread::spawn(move || pump(&mut from, &mut std::io::stderr().lock())));
    let status = child.wait();
    for pipe in [out, err].into_iter().flatten() {
        let _ = pipe.join();
    }
    match status {
        Ok(status) => match status.code() {
            Some(code) => ExitCode::from(code.clamp(0, 255) as u8),
            None => ExitCode::from(1),
        },
        Err(e) => {
            eprintln!("dolisty: {e}");
            ExitCode::from(1)
        }
    }
}

/// Copy everything from `from` to `to` as it arrives, flushing each piece.
fn pump(from: &mut impl Read, to: &mut impl Write) -> std::io::Result<()> {
    let mut buf = [0u8; 8192];
    loop {
        let n = from.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        to.write_all(&buf[..n])?;
        to.flush()?;
    }
}
