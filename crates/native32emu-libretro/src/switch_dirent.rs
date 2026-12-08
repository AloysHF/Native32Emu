//! `struct dirent` translation for the Switch builds.
//!
//! Rust's std is built for `aarch64-unknown-linux-gnu` and walks directories
//! with `readdir64`, decoding the glibc layout. newlib answers with its own,
//! smaller record (`sys/dirent.h` from devkitA64):
//!
//! ```text
//! newlib: { u16 d_ino; u8 d_type; char d_name[256] }   (name at offset 3)
//! glibc:  { u64 d_ino; i64 d_off; u16 d_reclen; u8 d_type; char d_name[256] }
//! ```
//!
//! The layouts live here, apart from the FFI, so the conversion can be tested
//! on the host.

/// aarch64 newlib's `struct dirent`; `ino_t` is 16-bit there.
#[repr(C)]
pub(crate) struct NewlibDirent {
    pub(crate) d_ino: u16,
    pub(crate) d_type: u8,
    pub(crate) d_name: [u8; 256],
}

/// glibc's aarch64 `struct dirent64`, which is what std reads back.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct GlibcDirent {
    pub(crate) d_ino: u64,
    pub(crate) d_off: i64,
    pub(crate) d_reclen: u16,
    pub(crate) d_type: u8,
    pub(crate) d_name: [u8; 256],
}

impl GlibcDirent {
    pub(crate) const EMPTY: Self = Self {
        d_ino: 0,
        d_off: 0,
        d_reclen: 0,
        d_type: 0,
        d_name: [0; 256],
    };
}

pub(crate) fn convert(entry: &NewlibDirent) -> GlibcDirent {
    GlibcDirent {
        d_ino: u64::from(entry.d_ino),
        d_off: 0,
        d_reclen: std::mem::size_of::<GlibcDirent>() as u16,
        d_type: entry.d_type,
        d_name: entry.d_name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn newlib_layout_matches_the_devkita64_header() {
        assert_eq!(offset_of!(NewlibDirent, d_name), 3);
        assert_eq!(size_of::<NewlibDirent>(), 260);
    }

    #[test]
    fn glibc_layout_matches_what_std_decodes() {
        assert_eq!(offset_of!(GlibcDirent, d_off), 8);
        assert_eq!(offset_of!(GlibcDirent, d_reclen), 16);
        assert_eq!(offset_of!(GlibcDirent, d_type), 18);
        assert_eq!(offset_of!(GlibcDirent, d_name), 19);
    }

    #[test]
    fn conversion_keeps_inode_type_and_name() {
        let mut src = NewlibDirent {
            d_ino: 0x1234,
            d_type: 4, // DT_DIR
            d_name: [0; 256],
        };
        src.d_name[..5].copy_from_slice(b"a4980");

        let out = convert(&src);

        assert_eq!(out.d_ino, 0x1234);
        assert_eq!(out.d_type, 4);
        assert_eq!(&out.d_name[..5], b"a4980");
        assert_eq!(out.d_name[5], 0);
        assert_eq!(usize::from(out.d_reclen), size_of::<GlibcDirent>());
    }
}
