# Architecture

cog is a Rust workspace with four crates designed around a layered dependency model.

## Crate Dependency Graph

```
┌─────────────────────────────────┐
│          cog (CLI)              │
│  search · rewrite · stats       │
├──────────┬──────────┬───────────┤
│          │          │           │
│ cog-     │ cog-     │           │
│ transform│ query    │           │
│          │          │           │
├──────────┴──────────┤           │
│     cog-core        │           │
│  types · match · err│           │
└─────────────────────┘           │
```

## Core Concepts

### Pattern
A pattern is a sequence of `Segment` values — either literal text or a `Hole` with a named capture and type constraint.

### Match Engine
The match engine scans source text linearly:
1. Locate the first literal segment to anchor the search
2. For each hole, capture text until the next literal segment
3. Validate holes against their type constraints (ident, num, str, balanced)
4. Return a structured `Match` with all captured values

### Rewrite Engine
Takes a `Match` result and a template string, then substitutes `:[hole_name]` references with captured values.

## Design Decisions

- **Zero dependencies**: All crates use only Rust stdlib. No regex, no serde, no clap.
- **No AST parsing**: cog uses lightweight pattern matching instead of full grammar parsing, making it fast and language-agnostic.
- **Workspace separation**: Each concern lives in its own crate, making testing and benchmarking independent.
