use crate::ffi::shared::{BorrowedString, try_or_null};
use mpclipboard_generic_client::MPClipboard;

#[unsafe(no_mangle)]
pub extern "C" fn mpclipboard_roots_new() -> Box<Roots> {
    Box::new(Roots(Vec::new()))
}

#[unsafe(no_mangle)]
pub extern "C" fn mpclipboard_roots_add(roots: &mut Roots, der: BorrowedBytes) {
    roots.0.push(der.as_bytes().to_vec());
}

#[unsafe(no_mangle)]
pub extern "C" fn mpclipboard_new_inline_with_roots(
    url: BorrowedString,
    token: BorrowedString,
    id: BorrowedString,
    roots: Box<Roots>,
) -> Option<Box<MPClipboard>> {
    let url = try_or_null!(url.as_str());
    let token = try_or_null!(token.as_str());
    let id = try_or_null!(id.as_str());

    let mpclipboard = try_or_null!(MPClipboard::new_inline_with_roots(url, token, id, roots.0));
    Some(Box::new(mpclipboard))
}

#[repr(C)]
pub struct BorrowedBytes {
    ptr: *const u8,
    len: usize,
}

impl BorrowedBytes {
    pub(crate) const fn as_bytes(&self) -> &[u8] {
        unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
    }
}

pub struct Roots(Vec<Vec<u8>>);
