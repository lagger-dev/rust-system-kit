# Rust System Kit

A cross-platform system diagnostics and inventory toolkit written in Rust.

## Features

- System and hardware summary
- Recursive disk usage scan
- Active network interface inventory
- Environment variable inspection
- Complete report with JSON output
- Windows and Linux support

## Build

```bash
cargo build --release
```

## Usage

```bash
rust-system-kit system
rust-system-kit disk C:\Users\Name\Downloads --top 20 --min-size 1
rust-system-kit disk /home/user --top 20
rust-system-kit network
rust-system-kit env --prefix rust
rust-system-kit all
rust-system-kit --format json all
```

## JSON

Every command supports `--format json`:

```bash
rust-system-kit --format json system
rust-system-kit --format json disk . --top 10
```

## License

MIT
