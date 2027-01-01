# Standalone Emulator

This guide covers installing and running the standalone `native32-emu` binary,
loading individual games or ZIP packages, keyboard and gamepad controls,
cheats, display scaling, and every command-line option.

## Installation

Download the latest standalone binary for your platform from the
[Releases](https://github.com/AloysHF/Native32Emu/releases) page.

You can also build it from source:

```bash
cargo build -p native32emu --release
```

The binary is produced at `target/release/native32-emu` (`.exe` on Windows).

## GUI launcher

Starting `native32-emu` with **no arguments** opens a launcher window instead of
printing a CLI error. It lets you pick a `.smf`, `.sgm`, or `.zip` game file
and spawns the same executable with explicit CLI arguments. Dropping a file sets
the game. No firmware or system directory is needed; the emulator reads no
external firmware tree.

The launcher shows the equivalent command line (`native32-emu.exe …`) live as
you edit the form, with a copy button for pasting into a terminal. An optional
extra-arguments field appends additional CLI flags (for example `--fullscreen`)
to both the preview and the launched process. The `添加参数` list is generated
from the real `native32-emu` CLI definition, so every available option is listed
with its Chinese description, value placeholder and default; clicking an entry
inserts it. Typing `--` shows matching completions, and the field checks the
input live: unknown options, missing values, options already set by the form,
duplicates and stray positional arguments are reported and block launching
until fixed.

Passing **any** argument — including `--help`, `--version`, a game path, or a
headless or screenshot flag — bypasses the launcher and keeps the command-line
behaviour described below. The launcher remembers the last game file and recent
games in the platform config directory (`%APPDATA%\native32emu` on Windows,
`~/Library/Application Support/native32emu` on macOS, `$XDG_CONFIG_HOME/native32emu`
or `~/.config/native32emu` on Linux). Child output goes to
`%TEMP%\native32emu-last-launch.log` and its tail is shown if the emulator exits
with an error. When started by double-click on Windows, the short-lived console
window is hidden; a terminal you opened yourself stays open.

The launcher UI lives in the shared [`emu-shell`](https://github.com/AloysHF/emu-shell)
crate so future emulator projects can reuse the same shell instead of copying
the window code.

## Loading Games

The standalone emulator accepts `.smf`, `.sgm`, and `.zip` files.

```bash
# Load a game directly
native32-emu path/to/game.smf

# Load a ZIP package containing FHUI.smf, NA32UI.smf, or a single game SMF
native32-emu path/to/game.zip
```

### ZIP Mode

When loading from a `.zip` file, the emulator starts the package's `FHUI.smf`
or `NA32UI.smf` menu. If neither is present (a single-game package), it loads
the archive's only `.smf`, preferring the one that matches the archive name.
The archive's directory layout is preserved during extraction, so relative
references to `.SSL` scenes and `.mpg` videos keep working. When the loaded SMF
launches a child SMF through `StartGame`,
pressing **ESC** during gameplay reloads the parent, which restores the menu
context the parent saved before launching, so the menu rebuilds the view it
suspended from. Internal `.ssl` scene changes remain part of the child game
and do not add return levels. Pressing **ESC** on the initial menu exits the
emulator.

The same relationship-based behavior applies outside ZIP mode: a directly
loaded SMF can launch a child and receive control again, while a directly
loaded file with no parent exits on **ESC**. Nested SMF launches return one
level at a time. RetroPad **Select** performs the same return operation in the
RetroArch core, but the core ignores Select instead of exiting when there is no
parent SMF (see the [RetroArch Core](RetroArch-Core.md) guide).

You can always print the built-in help with:

```bash
native32-emu --help
```

## Synopsis

```text
native32-emu [OPTIONS] <GAME_PATH>
```

## Options

| Option | Value | Default | Description |
|---|---|---|---|
| `<GAME_PATH>` | path | *required* | Path to the game file (`.smf`, `.sgm`, or `.zip`). For `.zip` files, extracts and loads `FHUI.smf`/`NA32UI.smf`, or the package's single game SMF. |
| `-s, --scale <N>` | `1`–`16` | `1` | Integer scaling factor for the window. |
| `-f, --fullscreen` | flag | off | Run in borderless fullscreen at the desktop resolution. |
| `-v, --volume <N>` | `0`–`100` | `100` | Volume level (`0` = mute, `100` = original). |
| `--swap-ab` | flag | off | Swap the A and B button actions. |
| `--auto-skip-cutscenes` | flag | off | Automatically skip logo/intro/cutscene videos instead of playing them. |
| `--debug` | flag | off | Enable debug/development mode. |
| `--remap <KEYCODE:KEY>` | string | — | Remap a Native32 keycode to a physical key. Repeatable. |
| `--cheat <RULE>` | string | — | Enable a cheat rule. Repeatable. |
| `--debug-cheats` | flag | off | Periodically log VM variables and sprites to help build cheat rules. |
| `--cheat-debug-interval <N>` | integer | `30` | Frames between cheat target debug logs. |
| `--cheat-debug-filter <GLOB>` | string | all | Only log VM variable names matching a case-sensitive glob (`*` and `?`). |
| `-S, --screenshot <PATH>` | path | — | Render some frames, save a PNG screenshot, then exit. |
| `--screenshot-frames <N>` | integer | `30` | Number of frames to run before the screenshot is taken. |
| `--show-gamepad` | flag | off | Draw an on-screen virtual gamepad overlay showing pressed keys. |
| `--no-gamepad` | flag | off | Disable physical gamepad polling (keyboard remains available). |
| `--repeat-delay <N>` | integer | `12` | Frames a held key waits before auto-repeat starts (see below). |
| `--repeat-period <N>` | integer (≥1) | `3` | Frames between auto-repeat pulses once repeating (see below). |
| `--filter <NAME>` | string | `nearest` | Pixel scaling filter: `nearest`, `bilinear`, `bicubic`, or `xbrz` (pixel-art). |

`--screenshot-frames` only has an effect together with `--screenshot`.

## Default Key Mappings

| Native32 Keycode | Physical Key | Action |
|---|---|---|
| `0x0200` | ← Left | Left |
| `0x0400` | → Right | Right |
| `0x1c00` | ↑ Up | Up |
| `0x1e00` | ↓ Down | Down |
| `0x4000` | Z | A |
| `0x8800` | X | B / Menu |

## Physical Gamepads

The standalone emulator polls the first connected physical gamepad (Xbox-style
pads, DualShock/DualSense, generic USB/Bluetooth controllers) in addition to
the keyboard. Keyboard and gamepad inputs are merged each frame; `--swap-ab`
applies to both.

| Control | Native32 Button |
|---|---|
| D-pad or left/right sticks (0.5 deadzone) | D-pad |
| South (Xbox A / PS Cross) | A |
| East (Xbox B / PS Circle) | B |
| Select / Back | Return to the parent SMF (or exit when there is no parent) |

Select is handled as a host back action on the rising edge of the press, the
same role ESC plays on the keyboard. It is not sent to the guest as a keycode.

Pass `--no-gamepad` to disable physical controllers and use keyboard-only
input. Connect/disconnect events are logged at info level.

```bash
# Keyboard only
native32-emu --no-gamepad game.smf

# Visualize the merged keyboard + gamepad mask
native32-emu --show-gamepad game.smf
```

On Linux, building from source requires the `libudev` development package
(`libudev-dev` on Debian/Ubuntu) in addition to the audio/window packages.

## Key Remapping

Use `--remap <KEYCODE:KEY>` to bind a Native32 keycode to a different physical
key. The keycode is hexadecimal (with or without the `0x` prefix) and must be
one of the keycodes in the table above. The key name is case-insensitive.

```bash
# Map the A button (0x4000) to the spacebar
native32-emu --remap "0x4000:space" game.smf

# Map directions to WASD (repeat the flag for each binding)
native32-emu \
  --remap "0x1c00:w" --remap "0x1e00:s" \
  --remap "0x0200:a" --remap "0x0400:d" game.smf
```

Supported key names: `a`–`z`, `0`–`9`, `space`, `enter`/`return`,
`left`, `right`, `up`, `down`, `escape`/`esc`. Invalid entries are ignored
with a warning.

## Cheats

Verified game-specific rules are listed in [Game Cheat Codes](Cheat-Codes.md).

Use `--cheat <RULE>` to apply a cheat rule. The option is repeatable, and rules
are applied every emulation tick after normal game logic. The RetroArch core
accepts the same rules through its emulator-handled cheat interface.

Supported rule forms:

- `var:<name>=<value>` — force a Native32 VM variable.
- `sprite:<name>.<field>=<value>` or `movie:<name>.<field>=<value>` — force a movie sprite field. Supported fields: `x`, `y`, `depth`, `frame`, `visible`, `playing`.
- `frame:goto=<n>` — force the main timeline to jump to a frame.
- `frame:playing=<bool>` — force the main timeline play/pause state.

Boolean values accept `1`/`0`, `true`/`false`, `on`/`off`, and `yes`/`no`.

To discover usable targets, run with `--debug-cheats`. The log lists current VM variables and sprite names/fields that can be used in `var:` and `sprite:` rules. Use `--cheat-debug-filter` to restrict variable names with a case-sensitive glob.

```bash
native32-emu --cheat "var:lives=99" game.smf
native32-emu --cheat "sprite:player.visible=0" game.smf
native32-emu --debug-cheats --cheat-debug-filter "p_*" game.smf
```

## Keypad Auto-Repeat (`--repeat-delay` / `--repeat-period`)

The original hardware keypad does not report a held key as pressed on every
frame. It emits an initial press, pauses for a short delay, then auto-repeats at
a fixed rate. Several games depend on the gap this produces.

The clearest example is the walk/run mechanic in some action games: holding a
direction makes the character walk, and the pause-then-repeat from auto-repeat
is what the game detects to break into a run. Without it, the character would
walk forever and never run.

`native32-emu` reproduces this behaviour. Both values are measured in frames at
30fps:

- `--repeat-delay` — how long a key must be held before it starts repeating.
  Default `12` (~0.4s).
- `--repeat-period` — the interval between repeats once repeating. Default `3`
  (~0.1s). Must be at least `1`.

The defaults match the hardware feel. You can tune them per preference:

```bash
# Trigger the run sooner and repeat faster
native32-emu --repeat-delay 10 --repeat-period 2 game.smf

# Slower, more deliberate repeats (e.g. for menus)
native32-emu --repeat-delay 16 --repeat-period 6 game.smf
```

Note: a very large `--repeat-delay` can make hold-to-run mechanics hard or
impossible to trigger, because the game's detection window may close before the
first repeat arrives.

## Scaling Filter (`--filter`)

The `--filter` option controls how the native-resolution framebuffer (typically
320×240) is upscaled to the display window size.

| Filter | Algorithm | Character |
|---|---|---|
| `nearest` | Nearest-neighbor | Sharp pixel edges, classic retro look (default) |
| `bilinear` | Bilinear interpolation | Smooth edges, reduces staircase artifacts |
| `bicubic` | Catmull-Rom bicubic | Sharper than bilinear, better edge preservation |
| `xbrz` | xBRZ pixel-art scaler | Smooth diagonals, sharp pixel edges, best for retro games |

The filter has no effect at `--scale 1` (no upscaling needed). At higher scale
factors the difference is most visible on diagonal lines and text:

```bash
# Sharp pixels (default)
native32-emu --scale 4 game.smf

# Smooth bilinear interpolation
native32-emu --scale 4 --filter bilinear game.smf

# Sharper bicubic (Catmull-Rom)
native32-emu --scale 4 --filter bicubic game.smf

# xBRZ pixel-art scaler (smooth diagonals, sharp edges)
native32-emu --scale 4 --filter xbrz game.smf
```

## Examples

```bash
# Basic usage
native32-emu path/to/game.smf

# Load from ZIP archive (menu collection or a single-game package)
native32-emu path/to/game.zip

# 2x scaling with 80% volume
native32-emu --scale 2 --volume 80 path/to/game.smf

# Fullscreen
native32-emu --fullscreen game.smf

# Swap A/B and skip intro videos
native32-emu --swap-ab --auto-skip-cutscenes game.smf

# Show the on-screen gamepad overlay
native32-emu --show-gamepad game.smf

# Disable physical controllers (keyboard only)
native32-emu --no-gamepad game.smf

# Take a screenshot after 30 frames and exit
native32-emu --screenshot screenshot.png --screenshot-frames 30 game.smf

# Fullscreen with smooth bilinear scaling
native32-emu --fullscreen --filter bilinear game.smf
```
