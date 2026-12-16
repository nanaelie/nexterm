# Contributing to NEXTERM

## Development

```bash
git clone <repository-url>
cd nexterm
cargo check
cargo test
cargo run
```

## Validation

Run formatting and checks before every change:

```bash
cargo fmt
cargo check
cargo test
cargo build --release
```

## Guidelines

- Preserve GTK4 and VTE4.
- Do not add GTK3 or replace VTE4.
- Keep terminal output local and do not add telemetry.
- Test shell startup and tab lifecycle with real interactive commands.
- Keep configuration backward-compatible.
- Update README shortcuts and features when behavior changes.
