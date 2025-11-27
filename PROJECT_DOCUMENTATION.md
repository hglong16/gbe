# GameBoy Emulator - Project Documentation

**Last Updated**: 2025-11-27
**Language**: Rust
**Edition**: 2024
**Platforms**: Desktop (SDL2), Web (WebAssembly)

---

## 🎯 Project Overview

GameBoy emulator được viết hoàn toàn bằng Rust, emulate kiến trúc phần cứng của Nintendo GameBoy (DMG - Dot Matrix Game). Project sử dụng Cargo workspace để share emulation logic giữa desktop và web platforms.

### Key Features
- ✅ CPU emulation (Sharp LR35902 instruction set)
- ✅ PPU (Picture Processing Unit) với sprite rendering
- ✅ Memory Bank Controllers (MBC1, MBC2, MBC3, MBC5)
- ✅ Timer và interrupt system
- ✅ Joypad input
- ✅ Battery-backed saves (desktop)
- ✅ Real-time clock (RTC) for MBC3
- ✅ Desktop frontend (SDL2)
- ✅ Web frontend (WASM)
- ✅ Built-in debugger (desktop)

### Not Implemented
- ❌ GameBoy Color (GBC) support
- ❌ Audio/Sound (APU)
- ❌ Save states (different from battery saves)
- ❌ Link cable / multiplayer
- ❌ Test suite
- ❌ Battery saves on WASM (needs localStorage)

---

## 📁 Project Structure

```
gbemu/
├── core/               # Platform-independent emulation core
│   └── src/
│       ├── cpu/        # CPU emulation (registers, opcodes, interrupts)
│       ├── ppu/        # PPU (tiles, sprites, rendering)
│       ├── cart/       # Cartridge & MBC implementations
│       ├── bus.rs      # Memory bus routing
│       ├── io.rs       # I/O registers & joypad
│       ├── timer.rs    # Timer implementation
│       ├── wram.rs     # Work RAM
│       └── utils.rs    # Utility functions
│
├── deskop/             # Desktop frontend (SDL2)
│   └── src/
│       ├── main.rs     # SDL2 window, rendering, input
│       └── debug.rs    # Debugger implementation
│
├── wasm/               # Web frontend (WebAssembly)
│   └── src/
│       └── lib.rs      # WASM bindings
│
├── html/               # Web UI
│   ├── index.html
│   ├── index.js
│   └── wasm.js
│
├── .claude/            # Claude Code documentation
│   ├── commands/       # Slash commands
│   ├── docs/           # Documentation repository
│   └── workflow/       # Workflow state tracking
│
├── CLAUDE.md           # Codebase guide for Claude Code
└── PROJECT_DOCUMENTATION.md  # This file
```

---

## 🚀 Current Status

**Version**: 0.1.0
**Status**: Core emulation functional, platforms working

### Recent Achievements
- ✅ Initial codebase analysis completed (2025-11-27)
- ✅ Comprehensive documentation system created
- ✅ CLAUDE.md guide written
- ✅ Architecture patterns documented in LEARNINGS.md
- ✅ Documentation workflow established

### In Progress
- 📋 None currently

### Upcoming Work
- 📋 Add test suite (ROM test harness)
- 📋 Implement audio (APU)
- 📋 Add save state support
- 📋 WASM battery save persistence (localStorage)
- 📋 Performance profiling & optimization
- 📋 More comprehensive debugger features

---

## 🛠️ Build & Development

### Prerequisites

**Desktop**:
- Rust toolchain (edition 2024)
- SDL2 libraries:
  - macOS: `brew install sdl2`
  - Linux: `sudo apt-get install libsdl2-dev`
  - Windows: Download SDL2 dev libraries

**WASM**:
- Rust toolchain
- wasm-pack: `cargo install wasm-pack`
- Web server for testing (python, node http-server, etc.)

### Build Commands

**Desktop Development**:
```bash
cd deskop
cargo build              # Debug build
cargo build --release    # Release build
cargo run path/to/rom.gb # Run with ROM
```

**WASM Development**:
```bash
cd wasm
wasm-pack build --target web

# Serve the HTML
cd ../html
python3 -m http.server 8080
# Open browser to http://localhost:8080
```

**Testing**:
```bash
cargo test --all  # (currently no tests)
```

### Running
```bash
# Desktop
./deskop/target/release/deskop path/to/game.gb

# Controls:
# Arrow keys = D-pad
# X = A button
# Z = B button
# Enter = Start
# Backspace = Select
# Space = Debug mode
```

---

## 🏗️ Architecture

### Core Design Principles

1. **Platform Independence**: Core emulation logic không depend vào SDL2/WASM
2. **Cycle Accuracy**: CPU, PPU, Timer synchronized theo clock cycles
3. **Clean Separation**: Memory bus routes all accesses, clean component boundaries
4. **Battery Safety**: Auto-save system với dirty tracking

### Component Interaction

```
CPU (execute opcodes)
 ├─> Bus (memory routing)
 │    ├─> Cart (ROM + RAM + MBC)
 │    ├─> PPU (VRAM, OAM, rendering)
 │    ├─> WRAM (work RAM)
 │    ├─> IO (joypad, timer)
 │    └─> HRAM (high RAM)
 │
 ├─> PPU.update(cycles) → render scanlines
 ├─> Timer.update(cycles) → interrupts
 └─> Interrupt handling → CPU vectors
```

### Memory Map

| Range         | Component    | Description                |
|---------------|--------------|----------------------------|
| 0x0000-0x7FFF | Cart ROM     | Cartridge ROM (banked)     |
| 0x8000-0x9FFF | PPU VRAM     | Video RAM (tiles)          |
| 0xA000-0xBFFF | Cart RAM     | External RAM (banked)      |
| 0xC000-0xDFFF | WRAM         | Work RAM                   |
| 0xE000-0xFDFF | Echo         | Mirror of WRAM             |
| 0xFE00-0xFE9F | OAM          | Sprite attribute table     |
| 0xFF00-0xFF7F | I/O          | I/O registers              |
| 0xFF80-0xFFFE | HRAM         | High RAM                   |
| 0xFFFF        | IE           | Interrupt Enable register  |

---

## 📚 Documentation

### For Developers
- **CLAUDE.md** - Start here! Comprehensive codebase guide
- **.claude/docs/LEARNINGS.md** - Implementation patterns and anti-patterns
- **.claude/docs/GUIDE.md** - Documentation navigation guide

### Documentation System
- Patterns documented as discovered
- Both correct ✅ and wrong ❌ examples shown
- Cross-referenced between files
- See `.claude/docs/GUIDE.md` for full structure

---

## 🐛 Known Issues & Limitations

### Compatibility
- **DMG only**: GameBoy Color (GBC) games may not work correctly
- **ROM compatibility**: Some games with unusual MBC behavior may have issues
- **Timing**: Cycle-accurate but not tested against all edge cases

### Platform-Specific

**Desktop**:
- ✅ Battery saves working (.sav files)
- ⚠️ SDL2 dependency required

**WASM**:
- ❌ Battery saves not persisted (need localStorage implementation)
- ⚠️ Performance depends on browser
- ✅ Works in modern browsers with WASM support

### Missing Features
- No audio/sound emulation
- No save states
- No debugger on WASM
- No test coverage

---

## 📊 Performance

### Target Performance
- **Frame rate**: 59.7 FPS (GameBoy native)
- **CPU clock**: 4.194304 MHz emulated
- **Display**: 160x144 pixels, 60 Hz

### Current Status
- Desktop: Runs at native speed with vsync
- WASM: Performance varies by browser, generally good

### Optimization Opportunities
- PPU rendering could be optimized
- Memory allocation reduction
- JIT compilation for CPU (advanced)

---

## 🔧 Development Workflow

### Adding New Features
1. Implement in `core/` if platform-independent
2. Add platform-specific code in `deskop/` or `wasm/`
3. Update documentation in LEARNINGS.md
4. Create feature doc if significant
5. Update this PROJECT_DOCUMENTATION.md

### Fixing Bugs
1. Reproduce issue
2. Add test case (once test suite exists)
3. Implement fix
4. Document pattern in LEARNINGS.md
5. Update relevant docs

### Documentation
See `.claude/docs/GUIDE.md` for full documentation workflow

---

## 📝 Technical Debt

### High Priority
- 🔴 **No test suite**: Need ROM test harness for CPU accuracy
  - Impact: Hard to verify correctness, regressions possible
  - Effort: Medium (2-3 days)
  - Solution: Use test ROMs (blargg's test suite)

- 🔴 **No audio**: APU not implemented
  - Impact: Games silent, some timing-dependent games may break
  - Effort: High (1-2 weeks)
  - Solution: Implement 4 audio channels + mixer

### Medium Priority
- 🟡 **WASM battery saves**: No persistence on web
  - Impact: Can't save progress on web version
  - Effort: Low (few hours)
  - Solution: localStorage or IndexedDB integration

- 🟡 **Limited debugger**: Desktop only, basic features
  - Impact: Harder to debug issues
  - Effort: Medium (3-5 days)
  - Solution: Enhance debugger, add WASM support

### Low Priority
- 🟢 **No save states**: Only battery saves work
  - Impact: Convenience feature missing
  - Effort: Low (1-2 days)
  - Solution: Serialize/deserialize all emulator state

- 🟢 **Code cleanup**: Allow directives in core/lib.rs
  - Impact: Hides warnings during development
  - Effort: Low (ongoing)
  - Solution: Fix warnings, remove allow directives

---

## 🎓 Learning Resources

### GameBoy Documentation
- [Pan Docs](https://gbdev.io/pandocs/) - Comprehensive GB technical reference
- [The Cycle-Accurate Game Boy Docs](https://github.com/AntonioND/giibiiadvance/tree/master/docs)
- [GB CPU Manual](http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf)

### Emulation Resources
- [blargg's test ROMs](https://github.com/retrio/gb-test-roms) - CPU/PPU test suite
- [GB opcodes table](https://www.pastraiser.com/cpu/gameboy/gameboy_opcodes.html)

### This Codebase
- `CLAUDE.md` - Architecture and patterns
- `.claude/docs/LEARNINGS.md` - Implementation patterns
- Code comments throughout core/

---

## 📧 Project Info

**Repository**: Local development
**License**: Not specified
**Author**: longlanh

**Documentation System**: Claude Code workflow
**Last Documentation Update**: 2025-11-27
