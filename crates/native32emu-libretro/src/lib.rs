// native32emu-libretro - the libretro core front-end for Native32Emu.
//
// This crate is built as a `cdylib` named `native32emu_libretro`, producing
// `native32emu_libretro.{dll,so,dylib}` which RetroArch can load directly
// (no post-build renaming required). All emulation logic lives in the shared
// `native32emu` core crate; this crate only implements the libretro C API.

#![allow(clippy::upper_case_acronyms)]

#[cfg(feature = "libnx")]
mod newlib;
// Used by newlib.rs, and tested on the host
#[cfg_attr(not(feature = "libnx"), allow(dead_code))]
mod switch_dirent;
#[cfg(all(
    feature = "libnx",
    not(all(target_arch = "aarch64", target_os = "linux"))
))]
compile_error!("the libnx feature is only for the Switch build (aarch64-unknown-linux-gnu, see .gitlab-ci.yml)");

pub mod libretro;
