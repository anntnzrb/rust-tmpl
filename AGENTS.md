# AGENTS.md

## Directory & Workspace Structure

```
.
├── Cargo.lock
├── Cargo.toml                  # Workspace root (pins versions, lints, profiles)
├── clippy.toml                 # Shared clippy test overrides
├── flake.lock
├── flake.nix                   # Flake orchestrator
├── nix/
│   └── parts/
│       ├── toolchain.nix       # Injected toolchain
│       ├── dev.nix             # Devshell
│       ├── packages.nix        # Release build
│       ├── checks.nix          # Hermetic CI suite
│       ├── formatter.nix       # Multi-language formatter
│       └── hooks.nix           # Pre-commit git hooks
└── crates/
    ├── app-core/               # Pure domain logic library
    │   ├── Cargo.toml
    │   └── src/lib.rs
    └── cli/                    # User-facing application binary
        ├── Cargo.toml
        └── src/main.rs
```

## Execution Contracts

Always use these deterministic commands during development turns:

| Goal | Command |
| :--- | :--- |
| **Fast Typecheck** | `cargo check --workspace` |
| **Run All Tests** | `cargo nextest run --workspace` |
| **Format Code** | `nix fmt` |
| **Hermetic Gate (Required before commit)** | `nix flake check` |
| **Release Build** | `nix build` |
| **Run Binary** | `nix run` |
