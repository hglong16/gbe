# GameBoy Emulator

A cross-platform Game Boy (DMG) emulator written in Rust, supporting both desktop (SDL2) and web (WebAssembly) platforms.

## ⚖️ Legal Disclaimer

This project is an **independent, open-source research and educational project**.

**NOT AFFILIATED**: This software is not affiliated with, endorsed by, or associated with Nintendo Co., Ltd. or any other company.

**NO COPYRIGHTED CONTENT**: This software does NOT contain and will NEVER include:
- Game Boy BIOS or boot ROM
- Copyrighted game ROMs
- Proprietary system files
- Encryption keys or firmware dumps
- Any copyrighted material from Nintendo or third parties

**USER RESPONSIBILITY**: To use this software, users MUST:
- Own the original Game Boy hardware
- Create their own ROM dumps from games they legally own
- Comply with all applicable copyright laws in their jurisdiction

**CLEAN-ROOM DEVELOPMENT**: This emulator was developed using:
- Publicly available technical documentation
- Clean-room reverse engineering techniques
- No leaked SDKs, proprietary documentation, or copyrighted code

**NO PIRACY SUPPORT**: The developers do NOT encourage, support, or condone:
- Software piracy
- Copyright infringement
- Circumvention of digital rights management (DRM)
- Distribution of copyrighted ROMs

**USE AT YOUR OWN RISK**: This software is provided "AS IS" without warranty of any kind. Users are solely responsible for ensuring their use complies with all applicable laws.

---

## Features

- **Accurate CPU Emulation**: Sharp LR35902 (Z80-like) instruction set
- **Full PPU Support**: Background, window, and sprite rendering with authentic timing
- **Audio**: 4-channel APU emulation (pulse, wave, noise channels)
- **Memory Bank Controllers**: Support for MBC1, MBC2, MBC3 (with RTC), MBC5
- **Cross-Platform**: Desktop (Windows, macOS, Linux) and Web (WebAssembly)
- **Battery Saves**: Persistent save data for games with battery-backed RAM
- **Save States**: Quick save/load functionality (F5/F9)
- **Debugger**: Built-in debugging tools with breakpoints (desktop only)
- **Modern UI**: Menu system with ROM library and settings

## Building from Source

### Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs))
- For desktop: SDL2 development libraries
  - macOS: `brew install sdl2 sdl2_ttf`
  - Ubuntu/Debian: `sudo apt-get install libsdl2-dev libsdl2-ttf-dev`
  - Windows: Download SDL2 development libraries from [libsdl.org](https://www.libsdl.org)
- For web: wasm-pack (`cargo install wasm-pack`)

### Desktop Version

```bash
cd deskop
cargo build --release

# Binary will be at: target/release/deskop
```

### Web Version

```bash
cd wasm
wasm-pack build --target web

# Serve the html/ directory with any static file server
cd ../html
python3 -m http.server 8080
```

## Usage

**IMPORTANT**: You must provide your own legally obtained ROM dumps from games you own.

### Desktop

Launch the application and use the menu system:

```bash
cargo run --release
```

Or provide a ROM path directly:

```bash
cargo run --release path/to/your-legal-rom.gb
```

### Web

1. Build the WASM module (see above)
2. Serve the `html/` directory
3. Open in your browser
4. Load your legally obtained ROM file

## Controls

### Gameplay
- **Arrow Keys**: D-Pad
- **X**: A Button
- **Z**: B Button
- **Enter**: Start
- **Backspace**: Select

### Desktop-Specific
- **Space**: Enter debug mode (step-through debugging)
- **F5**: Save state
- **F9**: Load state
- **ESC**: Return to menu / Exit game

### Menu Navigation
- **↑/↓**: Navigate menu items
- **Enter**: Select item
- **ESC**: Go back

## Architecture

The project is organized as a Cargo workspace with three crates:

- **`core/`**: Platform-independent emulation library
  - CPU, PPU, APU emulation
  - Memory bus and cartridge handling
  - No platform-specific dependencies

- **`deskop/`**: SDL2-based desktop frontend
  - Window management and rendering
  - Audio queue management
  - Input handling
  - Menu system and UI
  - Debugger interface

- **`wasm/`**: WebAssembly bindings
  - WASM-compatible API
  - Browser integration
  - Canvas rendering

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting pull requests.

**Code Requirements**:
- All code must be original or properly licensed open-source
- NO leaked SDKs, proprietary documentation, or copyrighted material
- Follow Rust best practices and project code style
- Include tests for new features

## Testing

The emulator is tested against publicly available test ROMs:

- Blargg's test ROMs (CPU instruction tests)
- mooneye-gb test suite (hardware tests)
- dmg-acid2 (PPU rendering test)

All test ROMs used are in the public domain or have permissive licenses.

## Technical Documentation

For developers working on the emulator, see:

- [CLAUDE.md](CLAUDE.md) - Project overview and architecture
- [PROJECT_DOCUMENTATION.md](PROJECT_DOCUMENTATION.md) - Detailed technical documentation
- [CREDITS.md](CREDITS.md) - Sources and attributions

## Accuracy

This emulator aims for high accuracy:
- Cycle-accurate CPU emulation
- Scanline-accurate PPU rendering
- Accurate APU timing and audio synthesis
- Proper memory timing and edge cases

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

This project was built using publicly available technical documentation:
- Pan Docs (Game Boy technical reference)
- gbdev.io community resources
- Imran Nazar's "GameBoy Emulation in JavaScript"
- The Cycle-Accurate Game Boy Docs by AntonioND

No proprietary or copyrighted materials were used in development. See [CREDITS.md](CREDITS.md) for complete attribution.

## Disclaimer

Game Boy is a trademark of Nintendo Co., Ltd. This project is not affiliated with or endorsed by Nintendo.
