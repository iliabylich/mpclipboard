#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod linux_macos;
mod shared;
