//! Hard crashes on Windows: the last-chance exception filter writes the
//! report and opens Dolisty again, then leaves the crash to Windows.

use super::{chain, write, yes, CRASH};
use crate::relaunch::{self, Launch, Why};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use windows_sys::Win32::System::Diagnostics::Debug::{
    SetUnhandledExceptionFilter, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows_sys::Win32::System::Threading::SetThreadStackGuarantee;

static LAUNCH: OnceLock<Launch> = OnceLock::new();
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn install(launch: &Launch) {
    let _ = LAUNCH.set(*launch);
    // SAFETY: the filter lives as long as the program. The guarantee leaves
    // it room to run when the stack has run out.
    unsafe {
        let mut room = 64 * 1024;
        SetThreadStackGuarantee(&mut room);
        SetUnhandledExceptionFilter(Some(on_exception));
    }
}

/// The program or library an address lies in, and how far into it.
pub fn module_of(address: usize) -> (String, usize) {
    let mut module = std::ptr::null_mut();
    let mut path = [0u16; 512];
    // SAFETY: with FROM_ADDRESS the name is an address, not text; the
    // buffer is as long as is said.
    let n = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            address as *const u16,
            &mut module,
        );
        if module.is_null() {
            return ("unknown".into(), address);
        }
        GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32)
    };
    let path = String::from_utf16_lossy(&path[..n as usize]);
    let name = path.rsplit('\\').next().unwrap_or_default().to_string();
    (name, address - module as usize)
}

unsafe extern "system" fn on_exception(info: *const EXCEPTION_POINTERS) -> i32 {
    const CONTINUE_SEARCH: i32 = 0;
    if BUSY.swap(true, Ordering::SeqCst) {
        return CONTINUE_SEARCH;
    }
    let record = info.as_ref().and_then(|i| i.ExceptionRecord.as_ref());
    let (code, address) = record.map_or((0, 0), |r| {
        (r.ExceptionCode as u32, r.ExceptionAddress as usize)
    });
    let what = match code {
        0xC000_0005 => "bad memory access",
        0xC000_00FD => "the stack ran out",
        0xC000_001D => "invalid instruction",
        0xC000_0374 => "damaged memory",
        _ => "exception",
    };
    let (module, offset) = module_of(address);
    let place = format!("{module}+{offset:#x}");
    write(
        CRASH,
        &place,
        &format!(
            "Doing: {}\nGraphics driver at work: {}\nError: {what} ({code:#010x})\nIn: {module}\nWhere: {place}\n",
            chain(),
            yes(eframe::graphics::at_work()),
        ),
        true,
    );
    if let Some(launch) = LAUNCH.get().filter(|l| l.may_follow_crash()) {
        relaunch::again(launch, Why::Crash);
    }
    CONTINUE_SEARCH
}
