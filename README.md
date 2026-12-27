# rill_

Rill is a small programming language written in Rust for experimenting with bytecode and virtual machines.

Its parser, compiler, and stack-based VM provide a starting point for adding language features. Use `--bytecode` to see how the compiler translates a program into VM instructions.

> **Project status:** Archived. Programs run sequentially. The original goal of concurrent execution remains unfinished.

## Installation

Precompiled binaries are available for:

- macOS (Apple Silicon and Intel)
- Linux (x64 and ARM64)
- Windows (x64)

Download the appropriate binary from [GitHub Releases](https://github.com/susorov/rill/releases).

For example, on macOS Apple Silicon:

```bash
tar -xzf rill-v0.1.0-alpha.9-macos-arm64.tar.gz
chmod +x rill
./rill --version
```

To install Rill into your user-level binary directory:

```bash
mkdir -p ~/.local/bin
mv rill ~/.local/bin/rill
```

Ensure `~/.local/bin` is included in your `PATH` to run `rill` from anywhere.

## Editor highlighting

Enable the TextMate Bundles plugin, then import the `editors/textmate` folder. `.rill` files use your editor's colors.

## Usage

Compile and execute a Rill program:
```bash
rill examples/basics/arithmetic.rill
```
Inspect the compiled bytecode without executing:
```bash
rill --bytecode examples/basics/arithmetic.rill
```
Additional commands:
```bash
rill --version
rill --help
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) describes the crates and how a source file becomes a running program.
- [Language grammar](docs/GRAMMAR.md) covers syntax, types, and variable declarations.
- [Bytecode guide](docs/BYTECODE.md) explains the VM instructions with a complete example.

## License

Rill is licensed under either the [MIT](LICENSE-MIT) or the
[Apache 2.0](LICENSE-APACHE) license, at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in Rill by you shall be dual licensed as above, without any
additional terms or conditions.
