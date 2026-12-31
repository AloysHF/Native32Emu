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

Native32 is a game format developed by Sunplus for DVD player and TV chipsets
(circa 2005–2011). Games use `.smf` or `.sgm` file extensions and feature a
stack-based, ActionScript-like virtual machine with raster graphics. Native32Emu
runs them on the desktop, in RetroArch, and in the browser.

## Features

- **Full Native32 format support** — file loading, header decryption, resource table parsing, and YUV & ARGB image decoding with DEFLATE and packbits/RLE decompression
- **Action bytecode VM** — 36 opcodes covering arithmetic, logic, string ops, control flow, sprites, and I/O, with a sprite/movie system for animation, cloning, visibility, and depth-sorted rendering
- **Audio playback** — finite/infinite-loop MP3 music mixed with raw 16-bit PCM sound effects (11025 Hz for YUV games, 22050 Hz for ARGB games), output as stereo
- **MPEG-1 cutscenes** — pure-Rust MPEG-1 video + MP2 audio decoder plays `SSL_PlayNext` logo/cutscene videos with no C dependency; skippable with A/B
- **ZIP and multi-file content** — load full collections (`FHUI.smf`/`NA32UI.smf`) or single-game packages directly from `.zip`, with seamless SSL level/file switching
- **Input and saves** — configurable keyboard remapping, gilrs-polled physical gamepads, and `.ssl_sav` save persistence
- **Cheat system** — modify VM variables, sprite properties, and frame state at runtime, with debug logging to discover cheat targets
- **Three frontends** — standalone `native32-emu` binary with scaling/fullscreen/volume, libretro core for RetroArch, and a WebAssembly [EmulatorJS core](https://github.com/AloysHF/Native32Emu/releases)

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (stable). Game files are not included; supply legally obtained `.smf`, `.sgm`, or `.zip` files separately.

```bash
cargo build -p native32emu --release
target/release/native32-emu path/to/game.smf
```

- **Desktop**: [Standalone Emulator](docs/Standalone-Emulator.md) — ZIP menu behavior, keyboard and gamepad controls, cheats, display settings, and all CLI options
- **RetroArch**: [RetroArch Core](docs/RetroArch-Core.md) — installation, supported platforms, RetroPad mapping, core options, and cheats
- **Browser**: [EmulatorJS Core](docs/EmulatorJS-Core.md) — online player, bundle layout, content packaging, and local builds

## Documentation

- [Architecture](docs/Architecture.md) — crate structure
- [Game File Formats](docs/Game-File-Formats.md) — `.smf`, `.SSL`, `.dat`, `.mpg`, and `.ssl_sav` formats
- [Game Compatibility](docs/Game-Compatibility.md) — 84 tested games with screenshots and descriptions
- [Standalone Emulator](docs/Standalone-Emulator.md), [RetroArch Core](docs/RetroArch-Core.md), [Cheat Codes](docs/Cheat-Codes.md)
- Libretro cores: [Android](docs/Android-Libretro-Core.md), [iOS](docs/iOS-Libretro-Core.md), [PS Vita](docs/PSV-Libretro-Core.md), [Switch](docs/Switch-Libretro-Core.md), [EmulatorJS](docs/EmulatorJS-Core.md)
- [Contributing](docs/CONTRIBUTING.md) and [Release Process](docs/Release-Process.md)

## Acknowledgments

- [n32emu](https://github.com/gatecat/n32emu) by Myrtle Shah — an earlier and simple Python implementation
- [BootlegGames Wiki](https://bootleggames.fandom.com/wiki/Native_32) — hardware documentation and game catalog
- [EVD Hardware Gameplay Recordings](https://www.youtube.com/watch?v=Y8LcdLGTNPQ&list=PLbIEtYwRsTQYFXR3dbWdDYSozlIQsRer3) — game recordings on actual EVD hardware

## License

This project is licensed under the [BSD 3-Clause License](LICENSE).
