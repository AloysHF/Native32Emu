# RetroArch Core

Native32Emu is available as a libretro core for RetroArch on Windows, Linux,
macOS, Android, and iOS. This guide covers installation, loading content,
supported frontend features, controls, core options, and cheats.

## Installation

### Online Updater

1. Open RetroArch.
2. Go to **Main Menu > Online Updater > Core Downloader**.
3. Select **Sunplus - Native32 (Native32Emu)**.

### Manual Installation

Download the core from the
[Releases](https://github.com/AloysHF/Native32Emu/releases) page. Copy
`native32emu_libretro.dll` (`.so` on Linux or `.dylib` on macOS) to
RetroArch's `cores/` directory, and copy `native32emu_libretro.info` to its
`info/` directory.

To build the core from source (requires [Rust](https://www.rust-lang.org/tools/install), stable):

```bash
cargo build -p native32emu-libretro --release
```

Cargo names the cdylib after its lib target, so this produces `native32emu.dll`
on Windows (`libnative32emu.so` on Linux, `libnative32emu.dylib` on macOS) under
`target/release/`. RetroArch expects the core file to be named
`native32emu_libretro.<ext>`, so rename it accordingly before dropping it into
RetroArch's `cores/` directory.

## Loading Games

1. Open RetroArch and select **Load Core > Sunplus - Native32 (Native32Emu)**.
2. Select **Load Content**.
3. Choose a `.smf`, `.sgm`, or `.zip` file.

## Mobile Platforms

The same libretro core architecture is available on mobile platforms, with
platform-specific installation requirements:

- [Android Libretro Core](Android-Libretro-Core.md)
- [iOS Libretro Core](iOS-Libretro-Core.md)

## Console Platforms

- [Switch Libretro Core](Switch-Libretro-Core.md)
- [PS Vita Libretro Core](PSV-Libretro-Core.md)

## Supported Features

- Video output using the XRGB8888 pixel format
- Stereo audio output with looping MP3 music and RAW PCM sound effects
- RetroPad input handling
- `.smf`, `.sgm`, and `.zip` content loading
- Save states
- Live core options
- Emulator-handled cheats through RetroArch's cheat interface

## RetroPad Button Mapping

| RetroPad Button | Native32 Keycode | Action |
|---|---|---|
| D-Pad Left | `0x0200` | Left |
| D-Pad Right | `0x0400` | Right |
| D-Pad Up | `0x1c00` | Up |
| D-Pad Down | `0x1e00` | Down |
| A (SNES East) | `0x8800` | B / Menu |
| B (SNES South) | `0x4000` | A |
| Select (Right Shift) | — | Return to the parent SMF |

Both left and right analog sticks map to the same Native32 directions as the
D-pad. An axis must pass 50% deflection to register; centering the stick
releases the direction. Diagonal movement is supported. No frontend
**Analog to Digital Type** conversion is required.

### Return Behavior

RetroPad **Select** is the core's back action. When one `.smf` application
launches another through `StartGame`, pressing Select reloads the parent SMF,
which restores the menu context the parent saved before launching, so the menu
rebuilds the view it suspended from. Nested SMF launches can be unwound one
level at a time.
Internal `.ssl` scene transitions do not create extra return levels, so Select
from any scene in the launched game still returns to its SMF launcher.

This behavior is based on the content launch relationship rather than the
container type or a menu filename. It works for menus loaded directly as well
as the `FHUI.smf`/`NA32UI.smf` menu or single-game SMF opened from a ZIP
package.
When the current session has no parent SMF, Select is ignored, so a stray
Select press cannot end a game that was loaded directly; use RetroArch's own
menu or exit hotkey to close the core instead.

Select is handled on the initial press only and is not sent to Native32 game
input. If Select is also configured as a RetroArch hotkey, remap either the
core action or the conflicting frontend hotkey.

## Core Options

Options are available from **Quick Menu > Core Options**. Changes apply live
without reloading the game.

| Option | Values | Default | Effect |
|---|---|---|---|
| Audio Volume (%) | 0-100 (steps of 10) | 100 | Output volume; 0 mutes |
| Key auto-repeat delay (frames) | 2-30 | 12 | Frames a held key waits before auto-repeat starts (~0.4s at 30fps) |
| Key auto-repeat period (frames) | 1-10 | 3 | Frames between auto-repeat pulses (~0.1s at 30fps) |
| Swap A/B buttons | disabled / enabled | disabled | Swaps the A and B button actions |
| Auto-skip cutscene videos | disabled / enabled | disabled | Skips logo, intro, and cutscene videos automatically |

The auto-repeat options reproduce the original keypad's typematic behavior,
which some games use to distinguish walking from running while a direction is
held.

## Cheats

Native32Emu uses RetroArch's **Emulator** cheat handler. Native32Emu rules are
sent to the core through the libretro cheat interface; they are not RetroArch
memory-address cheats. The code strings use the same syntax as the standalone
emulator:

- `var:<name>=<value>` - force a Native32 VM variable.
- `sprite:<name>.<field>=<value>` or `movie:<name>.<field>=<value>` - force a
  movie sprite field. Supported fields are `x`, `y`, `depth`, `frame`,
  `visible`, and `playing`.
- `frame:goto=<n>` - force the main timeline to jump to a frame.
- `frame:playing=<bool>` - force the main timeline play/pause state.

Boolean values accept `1`/`0`, `true`/`false`, `on`/`off`, and `yes`/`no`.

1. Load a game and open **Quick Menu > Cheats**.
2. Select **Add New Code to Top** or **Add New Code to Bottom**.
3. Open the new entry and set **Handler** to **Emulator**.
4. Enter a Native32Emu rule in **Code**, such as `var:p_hp=96`.
5. Set **Enabled** to **On**.
6. Return to the Cheats menu and select **Apply Changes**.

Use the standalone emulator's cheat debug options when you need to discover
variable and sprite names. Verified game-specific rules are listed in
[Game Cheat Codes](Cheat-Codes.md).

See the official
[RetroArch cheat code guide](https://docs.libretro.com/guides/cheat-codes/)
for more information about emulator-handled and RetroArch-handled cheats.
