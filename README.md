# Native32 Emulator —— A Native32 game emulator written in Rust

<p align="center">
  <img src="res/logo-banner.png" alt="Native32 Emulator" width="600">
</p>

<p align="center">
  <a href="https://aloyshf.github.io/Native32Emu/"><img src="https://img.shields.io/badge/Website-Native32Emu-E8553A?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/Native32Emu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/Native32Emu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/native32emu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fnative32emu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/Native32Emu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/Native32Emu" alt="Release"></a>
  <a href="https://github.com/AloysHF/Native32Emu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/Native32Emu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_Native32Emu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_Native32Emu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-BSD%203--Clause-blue.svg" alt="License: BSD 3-Clause"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

Native32 is a game format developed by Sunplus for DVD player and TV chipsets (circa 2005–2011). Games use `.smf` or `.sgm` file extensions and feature a stack-based, ActionScript-like virtual machine with raster graphics.

## Features

- **Full Native32 format support** — file loading, header decryption, resource table parsing
- **YUV & ARGB image decoding** — with packed-resource DEFLATE support, packbits/RLE decompression, and color space conversion
- **Action bytecode VM** — 36 opcodes covering arithmetic, logic, string ops, control flow, sprites, and I/O
- **Sprite/movie system** — animation, cloning, visibility control, depth-sorted rendering
- **Audio playback** — finite/infinite-loop MP3 music mixed with raw 16-bit PCM sound effects (11025Hz for YUV games, 22050Hz for ARGB games), output as stereo with mono sources duplicated across both channels
- **MPEG-1 cutscenes** — pure-Rust MPEG-1 video + MP2 audio decoder plays `SSL_PlayNext` logo/cutscene videos (no C dependency); skippable with A/B
- **ZIP archive support** — load full collections (`FHUI.smf`/`NA32UI.smf`) or self-contained single-game packages directly from `.zip` files
- **Keyboard input** — configurable key remapping
- **Physical gamepad support** — gilrs-polled controllers (D-pad/sticks, RetroPad face buttons, Select as back)
- **Save system** — `.ssl_sav` file persistence
- **SSL multi-file content** — seamless switching between game levels/files
- **CLI controls** — scaling, fullscreen, volume adjustment
- **Cheat system** — modify VM variables, sprite properties, and frame state at runtime; includes debug logging to discover cheat targets
- **RetroArch integration** — libretro core for use with RetroArch frontend
- **Browser support** — WebAssembly build packaged as a drop-in EmulatorJS core

## Usage

### Standalone Mode

Download the latest binary from the
[Releases](https://github.com/AloysHF/Native32Emu/releases) page.

Running `native32-emu` without any arguments opens a GUI launcher (pick a
`.smf`, `.sgm`, or `.zip` game file, or drag it in; preview and copy the
equivalent command line, and add extra CLI arguments via a picker with
completions and live validation). Passing any argument keeps the command-line
behaviour below unchanged.

```bash
native32-emu path/to/game.smf
```

See the [Standalone Emulator](docs/Standalone-Emulator.md) guide for
installation, ZIP menu behavior, keyboard and gamepad controls, cheats,
display settings, and all command-line options.

### RetroArch Mode

Install **Sunplus - Native32 (Native32Emu)** from RetroArch's Core Downloader, or install
the release files manually, then load a supported game through **Load Content**.
Press RetroPad **Select** to return from a child game to the SMF that launched
it; the menu reloads with its saved context, restoring the view it was on
before the launch. When there is no parent SMF, Select is ignored, so pressing
it while playing a directly loaded game never closes the core. This works for directly
loaded menus as well as ZIP packages.
Both analog sticks also control movement, with a 50% deadzone.

See the [RetroArch Core](docs/RetroArch-Core.md) guide for installation,
supported platforms and features, RetroPad mapping, core options, and cheats.

### Browser Mode (EmulatorJS)

Play in any modern browser with [EmulatorJS](https://emulatorjs.org). Download
`native32-emu-emulatorjs.zip` from the
[Releases](https://github.com/AloysHF/Native32Emu/releases) page and copy its
`cores/` folder into your EmulatorJS `data/` directory, then select the core
from a page:

```html
<script>
  EJS_player = "#game";
  EJS_core = "native32emu";
  EJS_gameUrl = "games/your-game.zip";
  EJS_pathtodata = "data/";
</script>
<script src="data/loader.js"></script>
```

The demo in this repository (`site/play.html`) plays any Native32 game the
visitor selects: pick a `.zip`, `.smf` or `.sgm` file and it runs locally in
the browser without uploading anything. See the
[EmulatorJS Core](docs/EmulatorJS-Core.md) guide for the bundle layout, content
packaging, saves, core options, and local builds.

## Building

Requires [Rust](https://www.rust-lang.org/tools/install) (stable).

### Standalone Mode (Default)

```bash
cargo build -p native32emu --release
cargo run -p native32emu --release -- path/to/game.smf
cargo run -p native32emu --release -- -f path/to/game.smf
```

The binary is produced at `target/release/native32-emu`.

### Libretro Core (for RetroArch)

```bash
cargo build -p native32emu-libretro --release
```

Cargo names the cdylib after its lib target, so this produces `native32emu.dll`
on Windows (`libnative32emu.so` on Linux, `libnative32emu.dylib` on macOS) under
`target/release/`. RetroArch expects the core file to be named
`native32emu_libretro.<ext>`, so rename it accordingly before dropping it into
RetroArch's `cores/` directory.

For Android cross-compilation, see [Android Libretro Core](docs/Android-Libretro-Core.md).
For iOS, see [iOS Libretro Core](docs/iOS-Libretro-Core.md).

### EmulatorJS Core (for the browser)

Builds require an activated emsdk 3.1.74 plus `7z`, `zip` and `git` (Linux,
macOS or WSL):

```bash
rustup toolchain install nightly --component rust-src
rustup +nightly target add wasm32-unknown-emscripten
cargo +nightly build -p native32emu-libretro --target wasm32-unknown-emscripten \
  --profile wasm-release -Zbuild-std=std,panic_abort
scripts/build-emulatorjs-core.sh
```

Artifacts land in `out/emulatorjs/` and `out/native32-emu-emulatorjs.zip`. See
[EmulatorJS Core](docs/EmulatorJS-Core.md) for the full pipeline.

## Testing

Run the unit tests:

```bash
cargo test --workspace
```

There is also a smoke test that loads every available game, runs it for a number
of frames, and checks that the emulator neither panics nor produces a blank
frame. It needs the (non-distributed) game assets, so it is `#[ignore]`d by
default and run on demand:

```bash
# Uses <repo>/tmp/native32_game by default, or set NATIVE32_GAME_DIR
cargo test -p native32emu-core --test smoke -- --ignored --nocapture
```

## Architecture

```
crates/
├── native32emu-core/            # Platform-independent emulator engine (library)
│   └── src/
│       ├── lib.rs               # Crate root (module declarations)
│       ├── emulator.rs          # Shared Emulator + VmHost (both front-ends)
│       ├── actions.rs           # Action opcode enum (36 opcodes)
│       ├── action_vm.rs         # Stack-based virtual machine
│       ├── audio_engine.rs      # MP3/PCM audio (rodio for standalone, buffer for libretro)
│       ├── content_loader.rs    # SSL multi-file content switching
│       ├── dat_loader.rs        # .dat metadata / thumbnail decoder (front-end menu)
│       ├── des_constants.rs     # DES permutation tables and S-boxes
│       ├── error.rs             # Error types
│       ├── file_browser.rs      # FHUI front-end game-list directory enumeration
│       ├── file_loader.rs       # File I/O, header parsing, resource tables
│       ├── frame_player.rs      # Main timeline frame playback (30fps)
│       ├── header_decryptor.rs  # Custom DES ECB header decryption
│       ├── image_decoder.rs     # YUV 4:2:0 and ARGB1555 image decoders
│       ├── input_handler.rs     # Input to keycode mapping (keyboard / RetroPad)
│       ├── renderer.rs          # Frame rendering with depth sorting
│       ├── save_manager.rs      # Save data persistence (.ssl_sav)
│       └── sprite_system.rs     # Movie/sprite instance management
├── native32emu/                 # Standalone binary (-> native32-emu)
│   └── src/
│       ├── main.rs              # Window loop and thin front-end
│       └── standalone/
│           ├── cli.rs           # Command-line argument parsing
│           ├── gamepad.rs       # Physical gamepad polling via gilrs
│           └── gamepad_overlay.rs  # On-screen virtual gamepad overlay
└── native32emu-libretro/        # libretro cdylib + EmulatorJS wasm staticlib
    ├── native32emu_libretro.info   # RetroArch core metadata
    └── src/
        ├── lib.rs               # cdylib/staticlib crate root
        └── libretro/
            ├── api.rs           # Exported libretro functions (retro_init, retro_run, etc.)
            ├── callbacks.rs     # Callback management for video/audio/input
            ├── constants.rs     # libretro constants
            ├── logger.rs        # Bridges the `log` crate to the libretro log interface
            └── types.rs         # libretro type definitions
```

## Game Compatibility

Game resources can be downloaded from [Baidu Netdisk](https://pan.baidu.com/s/1CuNeJe-RKXG_E-LhdI5ldg?pwd=aloy).

All 84 Native32 games in the test suite load and run without fatal errors.

| Category | Count | Status |
|----------|-------|--------|
| Main Menu | 1 | ✅ Pass |
| EACT (Action) | 11 | ✅ Pass |
| EELA (Educational) | 32 | ✅ Pass |
| EPOP (Hot/Featured) | 9 | ✅ Pass |
| EPUZ (Puzzle) | 24 | ✅ Pass |
| ESPG (Sport) | 3 | ✅ Pass |
| ETAB (Chess/Board) | 4 | ✅ Pass |
| **Total** | **84** | **✅ All Passed** |

For detailed game list with screenshots and descriptions, see [Game Compatibility](docs/Game-Compatibility.md).

## Contribute

Contributions are welcome! Whether you're interested in fixing bugs, adding features, improving documentation, or testing game compatibility, we'd love your help. See [CONTRIBUTING.md](docs/CONTRIBUTING.md) for details.

## Acknowledgments

- [n32emu](https://github.com/gatecat/n32emu) by Myrtle Shah — an earlier and simple Python implementation
- [BootlegGames Wiki](https://bootleggames.fandom.com/wiki/Native_32) — hardware documentation and game catalog
- [EVD Hardware Gameplay Recordings](https://www.youtube.com/watch?v=Y8LcdLGTNPQ&list=PLbIEtYwRsTQYFXR3dbWdDYSozlIQsRer3) — game recordings on actual EVD hardware

## License

This project is licensed under the [BSD 3-Clause License](LICENSE).
