//! Hard crashes on Linux and macOS: a signal handler writes the report and
//! opens Dolisty again. Everything it does is allowed in a signal handler,
//! except for finding the name of the library that failed, which comes last
//! and has a time limit.

use super::{hard_head, parts};
use crate::relaunch::{self, Launch, Why};
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

struct Ready {
    report: CString,
    unread: CString,
    name: Vec<u8>,
    head: Vec<u8>,
    program: CString,
    /// Kept for `argv`, which points into it.
    _args: Vec<CString>,
    argv: Vec<*const libc::c_char>,
    /// Seconds of the monotonic clock from which on a crash opens Dolisty again.
    again_from: i64,
}

static READY: AtomicPtr<Ready> = AtomicPtr::new(std::ptr::null_mut());
static BUSY: AtomicBool = AtomicBool::new(false);

const SIGNALS: [(libc::c_int, &str); 5] = [
    (libc::SIGSEGV, "bad memory access"),
    (libc::SIGBUS, "bad memory access (bus error)"),
    (libc::SIGILL, "invalid instruction"),
    (libc::SIGFPE, "arithmetic error"),
    (libc::SIGABRT, "abort"),
];

fn seconds() -> i64 {
    // SAFETY: `now` is written before it is read.
    unsafe {
        let mut now: libc::timespec = std::mem::zeroed();
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now);
        now.tv_sec as i64
    }
}

pub fn install(launch: &Launch) {
    let c = |bytes: &[u8]| CString::new(bytes).ok();
    let dir = super::dir();
    let _ = std::fs::create_dir_all(&dir);
    let name = format!("crash-{}-hard.txt", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    let Some(program) = relaunch::program() else {
        return;
    };
    let args: Vec<CString> = std::iter::once(program.to_string_lossy().into_owned())
        .chain(launch.next_args(Why::Crash))
        .filter_map(|a| c(a.as_bytes()))
        .collect();
    let mut argv: Vec<*const libc::c_char> = args.iter().map(|a| a.as_ptr()).collect();
    argv.push(std::ptr::null());
    let (Some(report), Some(unread), Some(program)) = (
        c(dir.join(&name).as_os_str().as_bytes()),
        c(dir.join("unread").as_os_str().as_bytes()),
        c(program.as_os_str().as_bytes()),
    ) else {
        return;
    };
    let ready = Box::new(Ready {
        report,
        unread,
        name: name.into_bytes(),
        head: hard_head().into_bytes(),
        program,
        _args: args,
        argv,
        again_from: seconds() + launch.crash_wait().as_secs() as i64,
    });
    READY.store(Box::into_raw(ready), Ordering::Release);
    for (signal, _) in SIGNALS {
        // SAFETY: the handler keeps to what a handler may do. It runs on the
        // stack Rust set aside for each thread, so it also works when the
        // normal one has run out.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = on_signal
                as extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void)
                as usize;
            action.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
            libc::sigemptyset(&mut action.sa_mask);
            libc::sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}

struct Out(libc::c_int);

impl Out {
    fn put(&self, bytes: &[u8]) {
        // SAFETY: the pointer and length are of one slice.
        unsafe { libc::write(self.0, bytes.as_ptr().cast(), bytes.len()) };
    }
    fn hex(&self, mut n: usize) {
        let mut buf = [b'0'; 18];
        let mut at = buf.len();
        loop {
            at -= 1;
            buf[at] = b"0123456789abcdef"[n & 15];
            n >>= 4;
            if n == 0 {
                break;
            }
        }
        self.put(b"0x");
        self.put(&buf[at..]);
    }
}

extern "C" fn on_signal(
    signal: libc::c_int,
    _info: *mut libc::siginfo_t,
    context: *mut libc::c_void,
) {
    // SAFETY: only async-signal-safe calls, on memory made ready before.
    unsafe {
        // The next time the signal ends the process as it always would.
        libc::signal(signal, libc::SIG_DFL);
        if BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        let Some(ready) = READY.load(Ordering::Acquire).as_ref() else {
            return;
        };
        // Whatever gets stuck below, the process ends.
        libc::signal(libc::SIGALRM, libc::SIG_DFL);
        libc::alarm(5);
        let create = libc::O_CREAT | libc::O_TRUNC | libc::O_WRONLY | libc::O_CLOEXEC;
        let mark = Out(libc::open(ready.unread.as_ptr(), create, 0o600));
        mark.put(&ready.name);
        libc::close(mark.0);
        let out = Out(libc::open(ready.report.as_ptr(), create, 0o600));
        out.put(&ready.head);
        out.put(b"Doing: ");
        let mut first = true;
        for part in parts() {
            if !first {
                out.put(b" > ");
            }
            first = false;
            out.put(part.as_bytes());
        }
        out.put(b"\nGraphics driver at work: ");
        out.put(if eframe::graphics::at_work() { b"yes" } else { b"no" });
        out.put(b"\nError: ");
        let what = SIGNALS.iter().find(|(s, _)| *s == signal);
        out.put(what.map_or("signal", |(_, text)| text).as_bytes());
        out.put(b"\n");

        if seconds() >= ready.again_from {
            open_again(ready);
        }

        // Which library it happened in. This one call is not promised to
        // work in a handler, so it comes last.
        let at = instruction(context);
        let mut found: libc::Dl_info = std::mem::zeroed();
        if at != 0 && libc::dladdr(at as *const libc::c_void, &mut found) != 0 {
            if !found.dli_fname.is_null() {
                let path = std::ffi::CStr::from_ptr(found.dli_fname).to_bytes();
                let name = path.rsplit(|b| *b == b'/').next().unwrap_or(path);
                out.put(b"In: ");
                out.put(name);
                out.put(b"\nWhere: ");
                out.put(name);
                out.put(b"+");
                out.hex(at.wrapping_sub(found.dli_fbase as usize));
                out.put(b"\n");
            }
            if !found.dli_sname.is_null() {
                out.put(b"Function: ");
                out.put(std::ffi::CStr::from_ptr(found.dli_sname).to_bytes());
                out.put(b"\n");
            }
        }
        libc::close(out.0);
        // Back to the failing instruction, which now ends the process and
        // leaves the system its own crash record.
        if signal == libc::SIGABRT {
            libc::raise(signal);
        }
    }
}

/// A copy of the process that turns into the new Dolisty.
unsafe fn open_again(ready: &Ready) {
    // Not `fork`: the C library would take locks that the crash may hold.
    #[cfg(target_os = "linux")]
    let child = libc::syscall(libc::SYS_clone, libc::SIGCHLD, 0, 0, 0, 0);
    #[cfg(not(target_os = "linux"))]
    let child = libc::fork();
    if child == 0 {
        libc::alarm(0);
        let mut none: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut none);
        libc::sigprocmask(libc::SIG_SETMASK, &none, std::ptr::null_mut());
        libc::execv(ready.program.as_ptr(), ready.argv.as_ptr());
        libc::_exit(127);
    }
}

/// The address of the instruction that failed; 0 where it is not known.
unsafe fn instruction(context: *mut libc::c_void) -> usize {
    if context.is_null() {
        return 0;
    }
    let context = &*(context as *const libc::ucontext_t);
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    return context.uc_mcontext.gregs[libc::REG_RIP as usize] as usize;
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    return context.uc_mcontext.pc as usize;
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    return (*context.uc_mcontext).__ss.__rip as usize;
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    return (*context.uc_mcontext).__ss.__pc as usize;
    #[cfg(not(any(
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")),
        all(target_os = "macos", any(target_arch = "x86_64", target_arch = "aarch64")),
    )))]
    {
        let _ = context;
        0
    }
}
