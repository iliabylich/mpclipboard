use crate::ffi::shared::try_or_null;
use mpclipboard_generic_client::MPClipboard;

#[unsafe(no_mangle)]
pub extern "C" fn mpclipboard_new_from_file() -> Option<Box<MPClipboard>> {
    let mpclipboard = try_or_null!(MPClipboard::new_from_file());
    Some(Box::new(mpclipboard))
}
