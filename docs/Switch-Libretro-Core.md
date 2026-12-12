# Switch Libretro Core

Native32Emu builds for both Nintendo Switch generations. Both builds are
experimental CI artifacts: neither has been run inside RetroArch on a console
yet, so nothing here is a support claim.

| Console | Artifact | Shape |
|---------|----------|-------|
| Switch 2 (libounce) | `native32emu_libretro_libounce.nro` | core NRO |
| Switch 1 (libnx) | `native32emu_libretro_libnx.nro` | RetroArch NRO with the core linked in |

The nightly and release workflows ship them as
`native32-emu-switch2-libretro.tar.gz` and `native32-emu-switch1-libretro.tar.gz`. The
libretro buildbot runs the two builds as `allow_failure` jobs; in this
repository's GitHub workflows they are part of the release pipeline.

## Switch 2 (libounce)

The core is built for `aarch64-unknown-linux-gnu` with the devkitA64 linker and
libounce's shared specs, converted to an NRO with `elf2nro`. It is the core
NRO only: Switch 2 keeps the frontend and cores in separate NROs, so testers
also need a libounce RetroArch frontend to load it. Rust has no libounce
target, so the glibc functions std expects come from the build image's C shim
(`/opt/libounce/rust/shims/newlib_shim.c`, the counterpart of
[newlib shims](#newlib-shims)), which the ci-templates job links into every
Rust core. libounce's loader only takes initial-exec TLS, and the prebuilt std
uses dynamic TLS, so std is rebuilt with the core (nightly, `-Z build-std`,
`-Z tls-model=initial-exec`).

Every undefined symbol of the core is checked against libounce and libstdc++,
and the build fails on a dynamic TLS relocation, before the NRO is produced,
so either fails the build instead of the console.

## Switch 1 (libnx)

RetroArch on Switch 1 does not load core files at runtime: each core NRO is a
RetroArch build with that core statically linked, assembled from
`native32emu_libretro_libnx.a` (in upstream that is `make platform=libnx`). The CI
job therefore builds the core as a static library (`--crate-type staticlib`
for `aarch64-unknown-linux-gnu`, `libnx` feature, cortex-a57), checks every
symbol the archive leaves undefined against libnx, newlib (`libc`,
`libsysbase`, `libm`) and libgcc, then feeds the archive to RetroArch's
`Makefile.libnx` as `libretro_libnx.a`. The resulting `retroarch_switch.nro`
is shipped as `native32emu_libretro_libnx.nro` next to `native32emu_libretro.info`.
That NRO is RetroArch itself with Native32Emu as its built-in core: copy it into
the Switch's `retroarch/cores` directory and launch it from hbmenu like any
other Switch 1 core NRO.

RetroArch is pinned to v1.22.2 and built for the same Cortex-A57 target inside
the libnx container RetroArch uses for its own Switch CI, so the link sees the
same devkitA64, libnx and portlibs as upstream. The NRO has not been run
inside RetroArch on a console yet.

The archive carries the newlib shims Rust needs, so those definitions are
linked into the RetroArch NRO as well. `--allow-multiple-definition` makes the
archive win over newlib for the shim names; RetroArch does not call the
glibc-only names the shims cover (`stat64`, `open64`, `readdir64`, `mmap64`),
so this is expected to be inert, but console testing still has to confirm it.

## newlib shims

The devkitPro toolchains use newlib, while Rust's standard library expects the
glibc ABI, so the Switch 1 build enables a shim module (`src/newlib.rs` in the
libretro crate, built by the `libnx` feature; the Switch 2 image's C shim does
the same): open flags, `struct stat` layout conversion, errno, `getrandom` from
the console's `randomGet`, futex waits as yields, `statx` reported as
unsupported so std falls back, `posix_memalign`, `readv`/`writev` built from
single `read`/`write` calls, and panics aborting instead of unwinding (there is
no unwinder).

Two conversions are also what make the filesystem usable from a core:

- `readdir64`: newlib's `struct dirent` is `{ u16 d_ino; u8 d_type;
  char d_name[256] }`, while std decodes the glibc layout. The shim repacks
  every entry (`src/switch_dirent.rs`, unit-tested on the host) so directory
  listing and exact-name matching work.
- `clock_gettime`: newlib answers `CLOCK_MONOTONIC` with `EINVAL` and
  `Instant::now()` panics, so monotonic clocks come from the system tick
  (19.2 MHz) and real time from `gettimeofday`.

On any target other than aarch64 Linux the feature is a compile error, where
the shims cannot work.

## Known limitations

- Neither NRO has been run inside RetroArch on a console. The Switch 1
  RetroArch NRO is a new link; the Switch 2 NRO has not been loaded anywhere.
- `mprotect` is a no-op: cores that generate or remap executable pages (JIT)
  cannot run on this build; a real port would need libnx's JIT API.
- There is no unwinder, so any panic aborts. Cores that rely on
  `catch_unwind` for recoverable panics need a per-core decision.
- `dirfd`/`fdopendir` are unsupported (newlib keeps `DIR` opaque), so
  recursive deletion through std (`remove_dir_all`) fails cleanly; listing
  directories works.

## Verification

- Switch 1: CI checks the archive's undefined symbols against libnx, newlib
  and libgcc, then links the archive into a RetroArch NRO. That NRO has not
  been run on a console yet.
- Switch 2: the build passes the TLS and symbol checks in CI. It has not been
  loaded anywhere yet.

Neither build has been exercised inside RetroArch on a console.

## Building locally

Both builds cross-compile to `aarch64-unknown-linux-gnu` and need devkitPro's
devkitA64; the Switch 2 build also needs libounce.

Switch 1 NRO (the CI job runs this inside `devkitpro/devkita64`, which already
has devkitA64, libnx, the Switch portlibs and the tools `Makefile.libnx` needs
once the Rust toolchain is installed):

```bash
export RUSTFLAGS="-C target-cpu=cortex-a57"
cargo rustc --release --target aarch64-unknown-linux-gnu \
  -p native32emu-libretro --features libnx --crate-type staticlib

mkdir -p /tmp/RetroArch
curl -fsSL https://github.com/libretro/RetroArch/archive/refs/tags/v1.22.2.tar.gz \
  | tar xz -C /tmp/RetroArch --strip-components=1
cp target/aarch64-unknown-linux-gnu/release/libnative32emu.a \
  /tmp/RetroArch/libretro_libnx.a
make -C /tmp/RetroArch -f Makefile.libnx -j"$(nproc)"
```

`/tmp/RetroArch/retroarch_switch.nro` is the playable core NRO; rename it to
`native32emu_libretro_libnx.nro` and keep `native32emu_libretro.info` beside it.

If you only need the archive for your own libnx frontend, stop after the
`cargo rustc` step; it lands at
`target/aarch64-unknown-linux-gnu/release/libnative32emu.a`.

Switch 2 NRO: the build is ci-templates' `rust-libounce.yml` (the
`libretro-build-libounce-aarch64` job in `.gitlab-ci.yml`), in the
`libretro-build-libounce-devkitpro` image, which has devkitA64, libounce, Rust
nightly with rust-src and the newlib shim. The `build-switch2` job of
`.github/workflows/nightly-build.yml` runs the same steps in a readable form.
