# Credits

## Technical Documentation

This emulator was developed using publicly available technical documentation and community resources. No proprietary Nintendo documentation or leaked materials were used.

### Primary Documentation Sources

- **Pan Docs** ([gbdev.io/pandocs](https://gbdev.io/pandocs/))
  Comprehensive Game Boy technical reference maintained by the gbdev community
  License: CC0 1.0 Universal (Public Domain)

- **gbdev.io** ([gbdev.io](https://gbdev.io))
  Community-maintained Game Boy development portal and documentation hub

- **The Cycle-Accurate Game Boy Docs** by AntonioND
  Detailed timing and hardware behavior documentation

- **Imran Nazar's "GameBoy Emulation in JavaScript"**
  Educational blog series explaining Game Boy emulation concepts
  [imrannazar.com/GameBoy-Emulation-in-JavaScript](http://imrannazar.com/GameBoy-Emulation-in-JavaScript)

### Hardware Research

- **GBEDG** (Game Boy Educational Development Group)
  Community research and documentation efforts

- **gbdev Wiki** ([gbdev.gg8.se/wiki](http://gbdev.gg8.se/wiki/))
  Historical Game Boy development information

## Open Source Libraries

This project uses the following open-source libraries:

### Core Dependencies
- **serde** ([github.com/serde-rs/serde](https://github.com/serde-rs/serde))
  Serialization framework for Rust
  License: MIT/Apache-2.0

- **wasm-timer** ([github.com/tomaka/wasm-timer](https://github.com/tomaka/wasm-timer))
  Cross-platform timer for Rust and WebAssembly
  License: MIT

### Desktop Frontend
- **SDL2** ([libsdl.org](https://www.libsdl.org))
  Simple DirectMedia Layer for graphics, audio, and input
  License: zlib

- **sdl2-sys** & **sdl2** Rust bindings
  Rust bindings for SDL2
  License: MIT

### Web Frontend
- **wasm-bindgen** ([github.com/rustwasm/wasm-bindgen](https://github.com/rustwasm/wasm-bindgen))
  Facilitating high-level interactions between Wasm and JavaScript
  License: MIT/Apache-2.0

- **wasm-pack** ([github.com/rustwasm/wasm-pack](https://github.com/rustwasm/wasm-pack))
  Tool for building Rust-generated WebAssembly packages
  License: MIT/Apache-2.0

## Inspiration and Reference

These open-source emulator projects served as inspiration for architectural decisions and approach to accuracy. **No code was copied from these projects** - they demonstrated what's possible with clean-room implementation:

- **Gambatte** ([github.com/sinamas/gambatte](https://github.com/sinamas/gambatte))
  Highly accurate Game Boy emulator
  License: GPL-2.0

- **SameBoy** ([github.com/LIJI32/SameBoy](https://github.com/LIJI32/SameBoy))
  Accurate Game Boy emulator with excellent debugging features
  License: MIT

- **mooneye-gb** ([github.com/Gekkio/mooneye-gb](https://github.com/Gekkio/mooneye-gb))
  Game Boy research project and emulator written in Rust
  License: GPL-3.0 / MIT

- **BGB** ([bgb.bircd.org](https://bgb.bircd.org/))
  Game Boy emulator with powerful debugging capabilities

## Testing Resources

Accuracy testing and validation performed using publicly available test ROMs:

### Test ROM Suites

- **Blargg's Test ROMs**
  Comprehensive CPU instruction and hardware behavior tests
  License: Public domain
  [gbdev.gg8.se/wiki/articles/Test_ROMs](http://gbdev.gg8.se/wiki/articles/Test_ROMs)

- **mooneye-gb Test Suite** by Joonas Javanainen
  Hardware behavior and timing tests
  License: MIT
  [github.com/Gekkio/mooneye-gb/tree/master/tests](https://github.com/Gekkio/mooneye-gb/tree/master/tests)

- **dmg-acid2** by Matt Currie
  PPU rendering accuracy test
  License: MIT
  [github.com/mattcurrie/dmg-acid2](https://github.com/mattcurrie/dmg-acid2)

- **Mealybug Tearoom Tests** by Matt Currie
  Advanced PPU timing and behavior tests
  License: MIT

## Community

Special thanks to the Game Boy development and emulation community:

- **gbdev Discord/IRC community** - For maintaining documentation and answering technical questions
- **EmuDev subreddit** - For emulation development discussions and resources
- **Pan Docs contributors** - For maintaining the most comprehensive Game Boy technical reference
- **Test ROM creators** - For providing tools to validate emulator accuracy

## Development Tools

- **Rust Programming Language** ([rust-lang.org](https://www.rust-lang.org/))
  License: MIT/Apache-2.0

- **Cargo** - Rust's package manager and build system

- **Visual Studio Code** - Development environment

- **Git** - Version control

## Educational Resources

Resources that helped understand emulation concepts:

- **"Writing a Game Boy Emulator" articles** by Imran Nazar
- **"The Ultimate Game Boy Talk"** by Michael Steil (33C3 conference)
- **Various gbdev community tutorials and guides**
- **CPU architecture documentation** for Z80 and Sharp LR35902

## Legal Note

All documentation, test ROMs, and libraries used in this project are either:
- In the public domain
- Licensed under permissive open-source licenses (MIT, BSD, Apache, CC0)
- Cited with proper attribution

**No proprietary Nintendo documentation, leaked SDKs, or copyrighted code was used in the development of this emulator.**

This emulator was created through clean-room reverse engineering based solely on publicly available information about Game Boy hardware architecture.

## Contributing

If you contribute to this project, you may add yourself to the contributors list here. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

---

**Disclaimer**: Game Boy is a trademark of Nintendo Co., Ltd. This project is not affiliated with or endorsed by Nintendo.
