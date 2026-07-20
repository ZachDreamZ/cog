# Contributing

Thanks for your interest in contribting to cog!

## Getting Started

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/my-feature`
3. Make your changes
4. Run tests: `cargo test --workspace`
5. Run clippy: `cargo clippy --workspace -- -D warnings`
6. Push and open a PR

## Code Style

- Follow standard Rust formatting (rustfmt)
- No unsafe code unless absolutely necessary
- Zero external dependencies in core crate
- Tests for all public functions

## Good First Issues

- Add support for more file extensions in the directory walker
- New hole types (e.g., `:[hex]`, `:[path]`)
- Performance benchmarks
- More test cases for edge cases
