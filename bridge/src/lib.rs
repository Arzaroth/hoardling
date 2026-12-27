pub mod live;
mod wire;
use std::ffi::{CString, c_char};

/// # Safety
/// `reply` must be null or come from `hoardling_next`, `hoardling_transfer_sources`, `hoardling_action`, `hoardling_report`, `hoardling_card_status` or `hoardling_transfer_limits`, and be freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hoardling_free(reply: *mut c_char) {
    if !reply.is_null() {
        drop(unsafe { CString::from_raw(reply) });
    }
}
