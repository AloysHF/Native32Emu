//! Nintendo Switch 1 build (libnx): the core is compiled for
//! `aarch64-unknown-linux-gnu`, whose std expects a few glibc functions that
//! newlib does not have, or has with other numbers and layouts. They are
//! provided here on top of libnx. Only built with the `libnx` feature; the
//! Switch 2 (libounce) build gets the same functions from its build image's
//! C shim (/opt/libounce/rust/shims/newlib_shim.c).
//!
//! The image has no unwinder the glibc std can use, so a panic aborts
//! instead of being caught at the C ABI.

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::os::raw::{c_char, c_int, c_long, c_uint};

use crate::switch_dirent::{convert, GlibcDirent, NewlibDirent};

extern "C" {
    fn __errno() -> *mut c_int;
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn stat(path: *const c_char, buf: *mut NewlibStat) -> c_int;
    fn fstat(fd: c_int, buf: *mut NewlibStat) -> c_int;
    fn lstat(path: *const c_char, buf: *mut NewlibStat) -> c_int;
    fn lseek(fd: c_int, offset: i64, whence: c_int) -> i64;
    fn unlink(path: *const c_char) -> c_int;
    fn rmdir(path: *const c_char) -> c_int;
    fn write(fd: c_int, buf: *const c_void, len: usize) -> isize;
    fn read(fd: c_int, buf: *mut c_void, len: usize) -> isize;
    fn readdir(dir: *mut c_void) -> *mut c_void;
    fn nanosleep(req: *const NewlibTimespec, rem: *mut NewlibTimespec) -> c_int;
    fn gettimeofday(tv: *mut Timeval, tz: *mut c_void) -> c_int;
    fn svcGetSystemTick() -> u64;
    fn aligned_alloc(align: usize, size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
    fn sched_yield() -> c_int;
    fn abort() -> !;
    fn randomGet(buf: *mut c_void, len: usize);
}

// glibc's numbers, which std uses, where newlib's differ.
const GLIBC_EINTR: c_int = 4;
const GLIBC_EINVAL: c_int = 22;
const GLIBC_ENOSYS: c_int = 38;
const AT_FDCWD: c_int = -100;
const AT_REMOVEDIR: c_int = 0x200;
const GLIBC_O_CREAT: c_int = 0o100;
const GLIBC_O_EXCL: c_int = 0o200;
const GLIBC_O_TRUNC: c_int = 0o1000;
const GLIBC_O_APPEND: c_int = 0o2000;
const NEWLIB_O_CREAT: c_int = 0x200;
const NEWLIB_O_EXCL: c_int = 0x800;
const NEWLIB_O_TRUNC: c_int = 0x400;
const NEWLIB_O_APPEND: c_int = 0x8;

// aarch64 syscall numbers std makes through syscall().
const SYS_FUTEX: c_long = 98;
const SYS_GETRANDOM: c_long = 278;
const FUTEX_WAKE: c_long = 1;

const MAP_ANONYMOUS: c_int = 0x20;
const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

/// The Switch system tick counter runs at 19.2 MHz on every model.
const SWITCH_TICK_FREQ: u64 = 19_200_000;

/// newlib's `struct stat` on aarch64 (104 bytes).
#[repr(C)]
struct NewlibStat {
    dev: u16,
    ino: u16,
    mode: u32,
    nlink: u16,
    uid: u16,
    gid: u16,
    rdev: u16,
    size: i64,
    atime: [i64; 2],
    mtime: [i64; 2],
    ctime: [i64; 2],
    blksize: i64,
    blocks: i64,
    spare: [i64; 2],
}

/// newlib's `struct timespec`; 64-bit `time_t` on aarch64.
#[repr(C)]
struct NewlibTimespec {
    tv_sec: i64,
    tv_nsec: i64,
}

/// aarch64 newlib's `struct timeval`.
#[repr(C)]
struct Timeval {
    tv_sec: i64,
    tv_usec: i64,
}

/// glibc's aarch64 `struct stat64` (128 bytes), what std reads.
#[repr(C)]
struct GlibcStat64 {
    dev: u64,
    ino: u64,
    mode: u32,
    nlink: u32,
    uid: u32,
    gid: u32,
    rdev: u64,
    pad1: u64,
    size: i64,
    blksize: i32,
    pad2: i32,
    blocks: i64,
    atime: [i64; 2],
    mtime: [i64; 2],
    ctime: [i64; 2],
    unused: [i32; 2],
}

#[repr(C)]
struct Iovec {
    base: *const c_void,
    len: usize,
}

fn set_errno(value: c_int) {
    unsafe { *__errno() = value };
}

fn convert_stat(rc: c_int, from: &NewlibStat, to: *mut GlibcStat64) -> c_int {
    if rc == 0 {
        unsafe {
            to.write(GlibcStat64 {
                dev: u64::from(from.dev),
                ino: u64::from(from.ino),
                mode: from.mode,
                nlink: u32::from(from.nlink),
                uid: u32::from(from.uid),
                gid: u32::from(from.gid),
                rdev: u64::from(from.rdev),
                pad1: 0,
                size: from.size,
                blksize: from.blksize as i32,
                pad2: 0,
                blocks: from.blocks,
                atime: from.atime,
                mtime: from.mtime,
                ctime: from.ctime,
                unused: [0; 2],
            })
        };
    }
    rc
}

#[no_mangle]
unsafe extern "C" fn __errno_location() -> *mut c_int {
    __errno()
}

/// Variadic in C; on aarch64 Linux a variadic integer travels like a fixed one.
#[no_mangle]
unsafe extern "C" fn open64(path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    let mut newlib = flags & 0o3; // access mode: the same numbers
    for (glibc, ours) in [
        (GLIBC_O_CREAT, NEWLIB_O_CREAT),
        (GLIBC_O_EXCL, NEWLIB_O_EXCL),
        (GLIBC_O_TRUNC, NEWLIB_O_TRUNC),
        (GLIBC_O_APPEND, NEWLIB_O_APPEND),
    ] {
        if flags & glibc != 0 {
            newlib |= ours;
        }
    }
    open(path, newlib, mode)
}

#[no_mangle]
unsafe extern "C" fn stat64(path: *const c_char, buf: *mut GlibcStat64) -> c_int {
    let mut st: NewlibStat = std::mem::zeroed();
    convert_stat(stat(path, &mut st), &st, buf)
}

#[no_mangle]
unsafe extern "C" fn fstat64(fd: c_int, buf: *mut GlibcStat64) -> c_int {
    let mut st: NewlibStat = std::mem::zeroed();
    convert_stat(fstat(fd, &mut st), &st, buf)
}

#[no_mangle]
unsafe extern "C" fn lstat64(path: *const c_char, buf: *mut GlibcStat64) -> c_int {
    let mut st: NewlibStat = std::mem::zeroed();
    convert_stat(lstat(path, &mut st), &st, buf)
}

#[no_mangle]
unsafe extern "C" fn fstatat64(
    dirfd: c_int,
    path: *const c_char,
    buf: *mut GlibcStat64,
    _flags: c_int,
) -> c_int {
    if dirfd != AT_FDCWD {
        set_errno(GLIBC_ENOSYS);
        return -1;
    }
    stat64(path, buf)
}

#[no_mangle]
unsafe extern "C" fn lseek64(fd: c_int, offset: i64, whence: c_int) -> i64 {
    lseek(fd, offset, whence)
}

/// Only anonymous memory (std's thread stack guards); no files are mapped.
#[no_mangle]
unsafe extern "C" fn mmap64(
    _addr: *mut c_void,
    len: usize,
    _prot: c_int,
    flags: c_int,
    _fd: c_int,
    _offset: i64,
) -> *mut c_void {
    if flags & MAP_ANONYMOUS == 0 {
        set_errno(GLIBC_ENOSYS);
        return MAP_FAILED;
    }
    let ptr = aligned_alloc(4096, len.div_ceil(4096) * 4096);
    if ptr.is_null() {
        return MAP_FAILED;
    }
    ptr.write_bytes(0, len);
    ptr
}

#[no_mangle]
unsafe extern "C" fn munmap(addr: *mut c_void, _len: usize) -> c_int {
    free(addr);
    0
}

/// newlib ships aligned_alloc but no posix_memalign, which std's allocator
/// calls. std always passes a power-of-two alignment >= sizeof(void *).
#[no_mangle]
unsafe extern "C" fn posix_memalign(memptr: *mut *mut c_void, align: usize, size: usize) -> c_int {
    let ptr = aligned_alloc(align, size);
    if ptr.is_null() {
        return 12; // ENOMEM
    }
    *memptr = ptr;
    0
}

#[no_mangle]
unsafe extern "C" fn getauxval(_kind: u64) -> u64 {
    0
}

/// getrandom (HashMap keys) from the console's random source; futex (std's
/// locks) by yielding, which a wait may always do spuriously; anything else
/// (statx) unsupported, so std falls back to the plain call.
#[no_mangle]
unsafe extern "C" fn syscall(number: c_long, a1: c_long, a2: c_long) -> c_long {
    match number {
        SYS_GETRANDOM => {
            randomGet(a1 as *mut c_void, a2 as usize);
            a2
        }
        SYS_FUTEX if a2 & 0x7f == FUTEX_WAKE => 0,
        SYS_FUTEX => {
            sched_yield();
            0
        }
        _ => {
            set_errno(GLIBC_ENOSYS);
            -1
        }
    }
}

#[no_mangle]
unsafe extern "C" fn getrandom(buf: *mut c_void, len: usize, _flags: c_uint) -> isize {
    randomGet(buf, len);
    len as isize
}

/// One process, and std only names its threads with it.
#[no_mangle]
unsafe extern "C" fn gettid() -> c_int {
    1
}

struct DirentBuffer(UnsafeCell<GlibcDirent>);

// SAFETY: the single entry is written and read back on the calling thread,
// before the next readdir64; newlib's readdir has the same non-reentrant
// contract. A core iterates one directory at a time on the libretro thread.
unsafe impl Sync for DirentBuffer {}

static DIRENT_BUFFER: DirentBuffer = DirentBuffer(UnsafeCell::new(GlibcDirent::EMPTY));

/// std's directory walkers use the 64-bit name and decode the glibc layout,
/// which aarch64 newlib does not use (16-bit inode, no offset or record
/// length), so each entry is repacked before std sees it.
#[no_mangle]
unsafe extern "C" fn readdir64(dir: *mut c_void) -> *mut c_void {
    let entry = readdir(dir);
    if entry.is_null() {
        return std::ptr::null_mut();
    }
    let out = &mut *DIRENT_BUFFER.0.get();
    *out = convert(&*entry.cast::<NewlibDirent>());
    (out as *mut GlibcDirent).cast::<c_void>()
}

/// newlib keeps `DIR` opaque to us.
#[no_mangle]
unsafe extern "C" fn dirfd(_dir: *mut c_void) -> c_int {
    set_errno(GLIBC_ENOSYS);
    -1
}

/// Only std's `remove_dir_all` wants it; newlib has no `fdopendir` and no way
/// to recover a path from the descriptor, so the call fails cleanly.
#[no_mangle]
unsafe extern "C" fn fdopendir(_fd: c_int) -> *mut c_void {
    set_errno(GLIBC_ENOSYS);
    std::ptr::null_mut()
}

#[no_mangle]
unsafe extern "C" fn openat64(
    dirfd: c_int,
    path: *const c_char,
    flags: c_int,
    mode: c_uint,
) -> c_int {
    if dirfd != AT_FDCWD {
        set_errno(GLIBC_ENOSYS);
        return -1;
    }
    open64(path, flags, mode)
}

#[no_mangle]
unsafe extern "C" fn unlinkat(dirfd: c_int, path: *const c_char, flags: c_int) -> c_int {
    if dirfd != AT_FDCWD {
        set_errno(GLIBC_ENOSYS);
        return -1;
    }
    if flags & AT_REMOVEDIR != 0 {
        rmdir(path)
    } else {
        unlink(path)
    }
}

/// newlib has no `writev`; each buffer goes out with its own write.
#[no_mangle]
unsafe extern "C" fn writev(fd: c_int, iov: *const Iovec, count: c_int) -> isize {
    let mut total: isize = 0;
    for i in 0..count.max(0) as usize {
        let entry = &*iov.add(i);
        let written = write(fd, entry.base, entry.len);
        if written < 0 {
            return if total > 0 { total } else { -1 };
        }
        total += written;
        if (written as usize) < entry.len {
            break;
        }
    }
    total
}

/// newlib has no `readv`; each buffer is filled with its own read.
#[no_mangle]
unsafe extern "C" fn readv(fd: c_int, iov: *const Iovec, count: c_int) -> isize {
    let mut total: isize = 0;
    for i in 0..count.max(0) as usize {
        let entry = &*iov.add(i);
        let filled = read(fd, entry.base.cast_mut(), entry.len);
        if filled < 0 {
            return if total > 0 { total } else { -1 };
        }
        total += filled;
        if (filled as usize) < entry.len {
            break;
        }
    }
    total
}

#[no_mangle]
unsafe extern "C" fn dlsym(_handle: *mut c_void, _name: *const c_char) -> *mut c_void {
    std::ptr::null_mut()
}

/// std's `Instant` asks for `CLOCK_MONOTONIC` and panics when newlib answers
/// EINVAL; monotonic clocks come from the system tick, and real time from
/// newlib's `gettimeofday`.
#[no_mangle]
unsafe extern "C" fn clock_gettime(clock: c_int, tp: *mut NewlibTimespec) -> c_int {
    if tp.is_null() {
        set_errno(GLIBC_EINVAL);
        return -1;
    }
    if clock == 0 {
        let mut tv = Timeval {
            tv_sec: 0,
            tv_usec: 0,
        };
        if gettimeofday(&mut tv, std::ptr::null_mut()) != 0 {
            return -1;
        }
        tp.write(NewlibTimespec {
            tv_sec: tv.tv_sec,
            tv_nsec: tv.tv_usec * 1000,
        });
        return 0;
    }
    let ticks = svcGetSystemTick();
    tp.write(NewlibTimespec {
        tv_sec: (ticks / SWITCH_TICK_FREQ) as i64,
        tv_nsec: (ticks % SWITCH_TICK_FREQ * 1_000_000_000 / SWITCH_TICK_FREQ) as i64,
    });
    0
}

/// std sleeps through `clock_nanosleep`; newlib only has `nanosleep`, and the
/// images carry no signals, so the clock id does not change the wait.
#[no_mangle]
unsafe extern "C" fn clock_nanosleep(
    _clock: c_int,
    _flags: c_int,
    req: *const NewlibTimespec,
    rem: *mut NewlibTimespec,
) -> c_int {
    nanosleep(req, rem)
}

/// Switch homebrew memory is executable, so JIT pages need no remapping.
#[no_mangle]
unsafe extern "C" fn mprotect(_addr: *mut c_void, _len: usize, _prot: c_int) -> c_int {
    0
}

#[no_mangle]
unsafe extern "C" fn sysconf(name: c_int) -> c_long {
    match name {
        30 => 4096, // _SC_PAGESIZE
        84 => 4,    // _SC_NPROCESSORS_ONLN
        2 => 100,   // _SC_CLK_TCK
        _ => {
            set_errno(GLIBC_EINVAL);
            -1
        }
    }
}

/// No signal handlers on these images, so `pause` reports an interrupted call
/// instead of blocking forever.
#[no_mangle]
unsafe extern "C" fn pause() -> c_int {
    set_errno(GLIBC_EINTR);
    -1
}

#[no_mangle]
unsafe extern "C" fn pthread_setname_np(_thread: u64, _name: *const c_char) -> c_int {
    0
}

#[no_mangle]
unsafe extern "C" fn sched_getaffinity(_pid: c_int, cpusetsize: usize, mask: *mut c_void) -> c_int {
    if !mask.is_null() && cpusetsize >= 4 {
        (mask as *mut u32).write(0xF);
    }
    0
}

/// Unsupported, so std falls back to stat64/fstat64.
#[no_mangle]
unsafe extern "C" fn statx(
    _dirfd: c_int,
    _path: *const c_char,
    _flags: c_int,
    _mask: c_uint,
    _buf: *mut c_void,
) -> c_int {
    set_errno(GLIBC_ENOSYS);
    -1
}

/// std looks up its own frames only for backtraces and unwinding.
#[no_mangle]
unsafe extern "C" fn dl_iterate_phdr(_callback: *mut c_void, _data: *mut c_void) -> c_int {
    0
}

// The unwinder the glibc std wants: a panic that would unwind aborts.
#[no_mangle]
unsafe extern "C" fn _Unwind_RaiseException(_exception: *mut c_void) -> c_int {
    abort()
}

#[no_mangle]
unsafe extern "C" fn _Unwind_Resume(_exception: *mut c_void) -> ! {
    abort()
}

#[no_mangle]
unsafe extern "C" fn _Unwind_DeleteException(_exception: *mut c_void) {}

/// `_URC_END_OF_STACK`: no frames to report.
#[no_mangle]
unsafe extern "C" fn _Unwind_Backtrace(_trace: *mut c_void, _data: *mut c_void) -> c_int {
    5
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetIP(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetIPInfo(_context: *mut c_void, before: *mut c_int) -> usize {
    if !before.is_null() {
        *before = 0;
    }
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetLanguageSpecificData(_context: *mut c_void) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetRegionStart(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetDataRelBase(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_GetTextRelBase(_context: *mut c_void) -> usize {
    0
}

#[no_mangle]
unsafe extern "C" fn _Unwind_SetGR(_context: *mut c_void, _index: c_int, _value: usize) {}

#[no_mangle]
unsafe extern "C" fn _Unwind_SetIP(_context: *mut c_void, _value: usize) {}
