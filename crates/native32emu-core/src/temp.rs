//! Temporary directories for ZIP extraction.
//!
//! Everywhere but the PS Vita the real `tempfile` crate is used. The Vita
//! build cannot take it: `tempfile` >= 3.4 depends on `rustix`, whose libc
//! bindings call `dirfd` unconditionally, and the `libc` crate never declared
//! `dirfd` for newlib targets, so `rustix` does not compile for
//! `armv7-sony-vita-newlibeabihf` (bytecodealliance/rustix#1576). Excluding
//! the dependency for that one target keeps every other platform on the
//! battle-tested crate and confines the substitute to `cfg(target_os = "vita")`.

#[cfg(not(target_os = "vita"))]
pub use tempfile::{tempdir, TempDir};

#[cfg(target_os = "vita")]
pub use vita::{tempdir, TempDir};

/// The Vita's own `tempdir()`/`TempDir`, same surface as the `tempfile` items
/// this module re-exports elsewhere. Compiled on the host under `cfg(test)`
/// as well, so the substitute stays covered by the normal test run.
#[cfg(any(test, target_os = "vita"))]
mod vita {
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// A unique directory under [`std::env::temp_dir`], deleted on drop.
    pub struct TempDir {
        path: PathBuf,
    }

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    /// Create a unique temporary directory.
    ///
    /// Uniqueness comes from pid + creation time + a process-wide counter,
    /// retried on collision the same way `tempfile` retries.
    pub fn tempdir() -> io::Result<TempDir> {
        let base = std::env::temp_dir();
        let pid = std::process::id();
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut last_err = None;
        for _ in 0..64 {
            let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("native32emu-{}-{}-{}", pid, stamp, seq));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(TempDir { path }),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last_err = Some(e),
                Err(e) => return Err(e),
            }
        }
        Err(last_err.unwrap_or_else(|| {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "could not create a temporary directory",
            )
        }))
    }

    impl TempDir {
        /// The directory's path, valid until the handle is dropped.
        pub fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            // Best effort, as `tempfile` does: a failed cleanup must not
            // panic during unwind.
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn creates_and_removes_the_directory() {
            let dir = tempdir().unwrap();
            let path = dir.path().to_path_buf();
            assert!(path.is_dir());
            assert!(path.starts_with(std::env::temp_dir()));
            drop(dir);
            assert!(!path.exists());
        }

        #[test]
        fn successive_calls_do_not_collide() {
            let a = tempdir().unwrap();
            let b = tempdir().unwrap();
            assert_ne!(a.path(), b.path());
            assert!(a.path().is_dir());
            assert!(b.path().is_dir());
        }
    }
}
