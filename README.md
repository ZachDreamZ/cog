<div align="center">
  <img src="assets/logo.svg" width="100" alt="cog logo"/>
  <h1>cog</h1>
  <p><strong>Code Query & Transformation Toolkit</strong></p>
  <p>
    <a href="#features">Features</a> ·
    <a href="#install">Install</a> ·
    <a href="#quick-start">Quick Start</a> ·
    <a href="#pattern-syntax">Pattern Syntax</a> ·
    <a href="#examples">Examples</a> ·
    <a href="#architecture">Architecture</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/Rust-1.70%2B-dea584?logo=rust" alt="Rust"/>
    <img src="https://img.shields.io/badge/license-MIT-blue" alt="License"/>
    <img src="https://img.shields.io/badge/dependencies-0-success" alt="Zero deps"/>
    <img src="https://img.shields.io/github/actions/workflow/status/ZachDreamZ/cog/ci.yml?branch=master&logo=github" alt="CI"/>
  </p>
</div>

**cog** is a fast, intuitive code search and transformation tool that understands code structure without needing a full parser. Use `:[holes]` to match variable parts — like grep with superpowers and codemod-level rewrite.

```bash
# Find all function definitions
cog search 'fn :[name:ident]()' src/

# Rename an API across the entire codebase
cog rewrite 'old_api(:[args])' 'new_api(:[args])' src/

# Count usages of async patterns
cog stats 'await :[expr]' src/ --by-file
```

---

## Features

- **Pattern matching with `:[holes]`** — match identifiers, numbers, strings, and balanced brackets
- **Typed holes** — constrain matches with `:[name:ident]`, `:[name:num]`, `:[[balanced]]`
- **Recursive search** — scan entire directory trees with smart file filtering
- **Safe rewrites** — transform matched code with template substitution, preview with diff
- **Statistics** — understand code patterns across your codebase
- **Zero dependencies** — pure Rust standard library
- **20+ languages supported** — Rust, Python, JS/TS, Go, Java, C/C++, Ruby, SQL, and more

## Install

### From source

```bash
git clone https://github.com/ZachDreamZ/cog.git
cd cog
cargo build --release
cp target/release/cog ~/.local/bin/
```

### Cargo

```bash
cargo install cog
```

## Quick Start

```bash
# Search for a literal pattern
cog search 'TODO' src/

# Match any function with a single parameter
cog search 'fn :[name](:[param])' src/

# Search with typed holes (identifiers only)
cog search 'let :[x:ident] = :[v:num]' src/

# Rewrite an API call across the codebase
cog rewrite 'client.fetch(:[url])' 'client.get(:[url])' src/

# Preview changes without writing
# (pipe to a patch file or use dry-run flag)
cog search 'sleep(:[n:num])' src/
```

## Pattern Syntax

| Pattern | Matches | Example |
|---------|---------|---------|
| `:[name]` | Any text (greedy) | `return :[val]` → `return 42` |
| `:[name:ident]` | Identifier `[a-zA-Z_][a-zA-Z0-9_]*` | `let :[x:ident] =` → `let count =` |
| `:[name:num]` | Number (integer or float) | `x = :[n:num]` → `x = 3.14` |
| `:[name:str]` | String literal `"..."` or `'...'` | `print(:[s:str])` → `print("hello")` |
| `:[[name]]` | Balanced brackets `{}`, `[]`, `()` | `if :[[cond]] {` → `if (a > 0) {` |
| `::` | Literal colon | `std::vec` |

### Type Constraints

Constraints give cog semantic awareness without needing a full parser:

- **`:ident`** — only matches valid identifiers (rejects digits, special chars)
- **`:num`** — only matches numeric literals
- **`:str`** — only matches quoted strings
- **`:[[ ]]`** — tracks bracket depth for balanced matching

## Examples

### Find all async callbacks

```bash
cog search '\.then(:[fn])' src/
```

### Migrate from callbacks to async/await

```bash
cog rewrite '\.then(:[fn])' '.then(async :[fn])' src/
```

### Find all places where a specific function is called

```bash
cog stats 'validate(:[input])' src/
```

## Architecture

![Architecture Diagram](assets/architecture.png)

cog is built as a Rust workspace with four crates:

| Crate | Description | Dependencies |
|-------|-------------|-------------|
| `cog-core` | Pattern types, match engine, file walking | 0 |
| `cog-query` | Pattern parser (`:[hole]` syntax) | core only |
| `cog-transform` | Rewrite rules with hole substitution | core, query |
| `cog` (CLI) | Binary: search, rewrite, stats subcommands | core, query, transform |

## Development

```bash
# Run all tests (40+ across 4 crates)
cargo test --workspace

# Run clippy
cargo clippy --workspace -- -D warnings

# Build release
cargo build --release --workspace
```

## License

MIT
