//! Keeping the plugin's library in memory once an editor has opened.

/// On Windows, softbuffer hands pixels to windows with the help of a thread it keeps, and finishes with a closed window
/// there a moment later. A host that let go of the library in that moment would take the thread's code away under it, so
/// from the first editor on the library stays until the host itself ends.
#[cfg(windows)]
pub(crate) fn keep() {
    use winsafe::{AddrStr, HINSTANCE, co};
    let here = AddrStr::Addr(keep as fn() as *mut std::ffi::c_void);
    // It fails for no library that runs this, and a host that never lets go of one needs none of it.
    let _ = HINSTANCE::GetModuleHandleEx(here, co::GET_MODULE_HANDLE_EX_FLAG::PIN);
}

/// Elsewhere no thread is left.
#[cfg(not(windows))]
pub(crate) fn keep() {}
