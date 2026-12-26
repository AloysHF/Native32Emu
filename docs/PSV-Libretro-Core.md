# PS Vita Libretro Core

Native32Emu builds as a libretro core for the PlayStation Vita. RetroArch on
the Vita is statically linked: it does not load core files at runtime, so the
CI job links the core into RetroArch itself and packages the result as a VPK.

| Console | Artifact | Shape |
|---------|----------|-------|
| PS Vita | `native32emu_libretro.vpk` | RetroArch with Native32Emu linked in (TITLE_ID `NATV00001`) |

The nightly and release workflows ship it as
`native32-emu-vita-libretro.tar.gz` next to `native32emu_libretro.info`.

The libretro buildbot runs the same build as the `libretro-build-vita-armv7`
job in `.gitlab-ci.yml` (`allow_failure`, like the Switch jobs), producing
`native32emu_libretro_vita.a` — the artifact shape `make platform=vita`
gives the C cores, for the buildbot's own packaging pipeline.

## Installation

1. On a real Vita, install the Pigs In A Blanket (PIB) shader-compiler
   modules at `ur0:data/external/libScePiglet.suprx` and
   `ur0:data/external/libshacccg.suprx` — the
   [PIB Configuration Tool](https://github.com/SonicMastr/PIB-Configuration-Tool/releases)
   and ShaRKF00D both install them. Without these modules RetroArch's GL
   video driver exits with `C2-12828-1` during startup.
2. Download `native32emu_libretro.vpk` from the
   [Releases](https://github.com/AloysHF/Native32Emu/releases) page, copy it to the
   memory card and install it with VitaShell.
3. Put the game files under `ux0:retrovita/roms/native32emu/`, keeping the
   layout the core expects — for example
   `ux0:retrovita/roms/native32emu/EACT/EBBLADE.smf` together with
   `ux0:retrovita/roms/native32emu/NA32SSL/...`. Launching RetroArch once also
   creates the folder. Supported extensions: `smf|sgm|zip`.
4. Start RetroArch from the LiveArea bubble. On every startup it ensures the
   needed settings in `ux0:data/retroarch/retroarch.cfg`
   (`video_driver = "gl"`, `always_reload_core_on_run_content = "false"`,
   `libretro_path = "builtin"`, `system_directory = "ux0:/retrovita/bios"`),
   creates
   `ux0:data/retroarch/retroarch-salamander.cfg`, and scans `ux0:retrovita/roms/native32emu/` into
   the playlist `ux0:data/retroarch/playlists/native32emu.lpl`.
5. Open **Playlists -> native32emu** and choose a game, or use **Load Content**
   to browse to the game file directly; the built-in core is used
   automatically.

The VPK's TITLE_ID is `NATV00001`, so it can be installed alongside the other
emulator VPKs without replacing them. A single multi-core VPK (salamander
launcher) is future work, not what these builds produce today.

To add more games later, copy them into `ux0:retrovita/roms/native32emu/` and restart RetroArch: the
startup scan refreshes the playlist automatically, with no config file or
playlist JSON to edit.

## How the build works

The core targets `armv7-sony-vita-newlibeabihf`, a Rust tier-3 target: rustup
ships no prebuilt standard library, so the build runs on a pinned nightly with
`rust-src` and rebuilds std from source (`-Z build-std=std,panic_abort`).
Three flags shape that build:

- `-Cpanic=immediate-abort` — the console has no unwinder; panics abort
  instead of unwinding (the pattern the rustc book documents for this
  target).
- `-Ctarget-feature=-neon` — the target enables NEON, which sends
  `simd-adler32` down an armv7 NEON path that uses unstable intrinsics.
  The scalar path is plenty for these emulators.
- The `vita`-only temporary-directory substitute described below.

The result is a `staticlib`. The job runs a symbol gate over the archive
(every strong undefined symbol must exist in vitasdk's newlib or libgcc),
copies it into the RetroArch tree as `libretro_vita.a`, and builds
`Makefile.vita` with `HAVE_VITAGLES=1` — the piglet path RetroArch's own
CI uses — which links RetroArch and the core into one `retroarch_vita.vpk`.

Before the build, the workflow writes `retroarch/psv_core_setup.h` with
this core's name, game directory and supported extensions. The RetroArch
source itself comes from the
[`AloysHF/RetroArch` `psv-static-core` branch](https://github.com/AloysHF/RetroArch/tree/psv-static-core),
which carries the shared Vita startup hook: it prepares the config files,
scans the game directory into a playlist, and makes Load Content offer the
built-in core when the core info list is empty.

The fork branch is based on upstream commit
[`1adb70d`](https://github.com/libretro/RetroArch/commit/1adb70d965ac23160e1c51bed0d48a52047d439c)
("vita: compatibility updates with latest SDK"): the `v1.22.2` tag predates
its gcc-15 cast fix and does not build against the buildbot image's
toolchain. Rebasing the fork branch onto a newer RetroArch release does
not require changes to this repository.

## Why `src/temp.rs` exists

ZIP content is extracted through `tempfile`. Since 3.4, `tempfile` depends on
`rustix`, whose libc bindings call `dirfd` unconditionally — and the `libc`
crate never declared `dirfd` for newlib targets, so `rustix` does not compile
for this target ([rustix#1576](https://github.com/bytecodealliance/rustix/issues/1576)).
Rather than downgrade or patch a dependency for every platform, the core
gates `tempfile` out of the Vita target only
(`[target.'cfg(not(target_os = "vita"))'.dependencies]`) and provides the
same `tempdir()`/`TempDir` surface in `crates/native32emu-core/src/temp.rs`.
Every other platform keeps using `tempfile` unchanged; the substitute is
compiled and unit-tested on the host through `cfg(test)`.

## Known limitations

- Boot and one gameplay run were verified on a real Vita (Enso 3.65 with
  the PIB modules installed): RetroArch 1.22.2 reaches the XMB menu with the
  core loaded and no errors in `retroarch.log`, and the game “赤刃”
  (`EBBLADE.smf` with its `NA32SSL` data tree) loads through the statically
  linked core, plays its intro, and reaches responsive gameplay. Other titles
  and Vita3K were not tested.
- ZIP extraction uses `std::env::temp_dir()` (`TMPDIR`, else `/tmp`). That
  path being writable on a real Vita has not been checked; if it is not,
  only ZIP content loading is affected, and `src/temp.rs` is where a
  different base directory would go.
- `mprotect` is a no-op in this environment: JIT cores cannot run here.
  Native32Emu is an interpreter, so it is unaffected.
- Panics abort: there is no unwinder, so a panic ends RetroArch rather than
  being caught.

## Verification

- The archive builds for `armv7-sony-vita-newlibeabihf` with std rebuilt
  from source; `retro_api_version` and the rest of the libretro ABI are
  exported.
- The symbol gate passes against vitasdk's newlib, libm and libgcc: no
  undefined strong symbol is left for the link to discover.
- `Makefile.vita HAVE_VITAGLES=1` links RetroArch plus the core and packs
  `retroarch_vita.vpk`; the ELF contains the Native32Emu emulation symbols.
- All of the above was run locally against VitaSDK 2026.08 before the CI
  job was written; CI repeats the same steps in the buildbot image.
- On a real Vita (Enso 3.65 with the PIB modules): RetroArch 1.22.2 opens
  the XMB menu with the core loaded over the GL video driver (`vita` EGL
  context) and leaves no `[ERROR]` line in `retroarch.log`. “赤刃” was then
  loaded from `EACT/EBBLADE.smf`: the core logs
  `Game loaded: .../EBBLADE.smf (320x240)`, runs at 30 Hz / 11025 Hz audio,
  streams the `NALOGO.MPG` cutscene and the `BBSTART`/`BBMENU`/`BBPLAY10`
  scenes, and the player sprite responds to RetroPad input.

## Building locally

Needs VitaSDK (with `taihen` installed for `HAVE_VITAGLES=1`) and a nightly
Rust with `rust-src`:

```bash
export VITASDK="$HOME/vitasdk"
export PATH="$VITASDK/bin:$PATH"
vdpm install taihen   # once

RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort -Ctarget-feature=-neon" \
cargo +nightly rustc -p native32emu-libretro \
  --release --target armv7-sony-vita-newlibeabihf \
  --crate-type staticlib -Z build-std=std,panic_abort

git clone --branch psv-static-core --depth 1 https://github.com/AloysHF/RetroArch.git retroarch
cp target/armv7-sony-vita-newlibeabihf/release/libnative32emu.a \
  retroarch/libretro_vita.a
cat > retroarch/psv_core_setup.h <<'EOF'
#define PSV_CORE_GAME_DIR "ux0:/retrovita/roms/native32emu"
#define PSV_CORE_GAME_EXTENSIONS "smf|sgm|zip"
#define PSV_CORE_NAME "Native32Emu"
#define PSV_CORE_PLAYLIST_FILE "native32emu.lpl"
EOF
cp res/logo_psv.png retroarch/pkg/vita/assets/ICON0.PNG
make -C retroarch -f Makefile.vita HAVE_VITAGLES=1 VITA_TITLE_ID=NATV00001 VITA_TITLE_NAME="Native32Emu RetroArch" -j"$(nproc)"
# -> retroarch/retroarch_vita.vpk
```
