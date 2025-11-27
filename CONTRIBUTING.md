# Contributing to GameBoy Emulator

Thank you for your interest in contributing! Please read these guidelines carefully before submitting any contributions.

## Code of Conduct

### Legal Requirements

**CRITICAL**: All contributions must comply with these legal requirements:

#### ✅ ALLOWED:
- Original code you wrote yourself
- Code from permissive open-source projects (MIT, BSD, Apache 2.0) with proper attribution
- Clean-room reverse engineering based on publicly available documentation
- Bug fixes and optimizations
- Documentation improvements

#### ❌ FORBIDDEN:
- Code from leaked SDKs or proprietary documentation
- Copyrighted BIOS, firmware, or system files
- Encryption keys or key generation tools
- ROM files or links to ROM sites
- Code copied from proprietary emulators
- Any Nintendo copyrighted or trademarked material

**If your contribution includes code from another source**, you MUST:
1. Ensure the source license is compatible (MIT, BSD, Apache 2.0)
2. Include proper attribution in comments
3. Add the source to CREDITS.md

### What Happens if You Violate These Rules

- Your PR will be immediately closed
- Your contribution will be removed from git history
- You may be banned from the project
- **The entire project could face legal action**

## How to Contribute

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/your-feature`
3. **Make your changes**:
   - Follow Rust best practices
   - Add tests for new features
   - Update documentation
4. **Commit with clear messages**: `git commit -m "Add feature: description"`
5. **Push to your fork**: `git push origin feature/your-feature`
6. **Open a Pull Request**

## Pull Request Checklist

Before submitting, verify:

- [ ] All code is original or properly licensed
- [ ] No copyrighted material included
- [ ] No leaked SDK or proprietary documentation used
- [ ] Tests pass: `cargo test --all`
- [ ] Code formatted: `cargo fmt --all`
- [ ] No compiler warnings: `cargo clippy --all`
- [ ] Documentation updated if needed
- [ ] Commit messages are clear

## Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Use meaningful variable names
- Add comments for complex logic
- Write unit tests for new functions
- Document public APIs

## Testing

```bash
# Run all tests
cargo test --all

# Test desktop build
cd deskop && cargo build --release

# Test wasm build
cd wasm && wasm-pack build --target web
```

## Architecture Guidelines

- **core/**: Keep platform-independent, no SDL2 or web APIs
- **deskop/**: SDL2-specific code only
- **wasm/**: WASM bindings and web-specific code

## Reporting Issues

When reporting bugs:
- Describe the expected behavior
- Describe the actual behavior
- Include steps to reproduce
- **DO NOT include copyrighted ROMs**
- Specify your platform (OS, Rust version)

## Questions?

Feel free to open an issue for questions about:
- Project architecture
- How to implement a feature
- Clarification on guidelines

**DO NOT ask about**:
- Where to get ROMs
- How to extract BIOS/firmware
- Bypassing copy protection

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
