# Contributing

## How to Contribute

1. **Fork** this repository
2. **Create** a feature branch (`git checkout -b feature/your-feature`)
3. **Commit** your changes (`git commit -m 'Add your feature'`)
4. **Push** to the branch (`git push origin feature/your-feature`)
5. **Open** a Pull Request

## Areas That Need Help

- **Game compatibility testing** — test more games and report issues with screenshots
- **VM opcode implementation** — some rare opcodes are not yet fully implemented
- **Platform ports** — macOS and Linux testing and packaging
- **Documentation** — improve docs and code comments
- **Bug reports** — if you find a game that doesn't work correctly, please open an issue
- **RetroArch integration** — compatibility testing across frontends

## Getting Started

Check the [open issues](https://github.com/AloysHF/Native32Emu/issues) for tasks labeled `good first issue` or `help wanted`. If you have questions, feel free to open a discussion issue.

To understand the Native32 game file formats (`.smf`, `.SSL`, `.dat`, `.mpg`, `.ssl_sav`) and their relationships, see [Game File Formats](Game-File-Formats.md).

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
