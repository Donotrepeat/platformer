# AGENTS.md - Platformer Game Project

## Project Overview

This is a Rust-based platformer game using the SDL2 library (`sdl2 = "0.38.0"`). The project is in early development with basic entity physics and weapon traits.

## Build Commands

```bash
# Build the project
cargo build

# Build in release mode
cargo build --release

# Run the application
cargo run

# Run in release mode
cargo run --release
```

### Testing

```bash
# Run all tests
cargo test

# Run a single test by name
cargo test test_name_here

# Run tests with output
cargo test -- --nocapture
```

### Linting & Formatting

```bash
# Run clippy for linting
cargo clippy

# Fix clippy warnings automatically
cargo clippy --fix

# Format code
cargo fmt

# Check formatting
cargo fmt --check
```

## Code Style Guidelines

### General Principles

- Use Rust 2024 edition (configured in Cargo.toml)
- Keep functions small and focused (max ~40 lines when possible)
- Use meaningful variable and function names in English
- Prefer explicit over implicit

### Naming Conventions

- **Variables**: `snake_case` (e.g., `player_speed`, `velocity`)
- **Functions**: `snake_case` (e.g., `update_position`, `calculate_damage`)
- **Structs/Enums**: `PascalCase` (e.g., `Player`, `DamageType`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `TIMESTEP`, `GRAVITY`)
- **Traits**: `PascalCase` (e.g., `Weapons`, `Renderable`)
- Avoid Dutch/non-English variable names (existing code uses Dutch like `snelheid` - prefer English)

### Imports

```rust
// Group imports by crate, then external, then std
use std::collections::HashMap;
use sdl2::Sdl;

// Use glob sparingly - prefer explicit imports
// Bad: use player::*;
// Good: use player::Player;
```

### Error Handling

- Use `Result<T, E>` for functions that can fail
- Avoid `.unwrap()` in production code
- Use `.expect()` only for truly unrecoverable errors (e.g., critical system initialization)
- Propagate errors with `?` operator

```rust
// Good
fn load_config() -> Result<Config, ConfigError> {
    let file = File::open("config.json")?;
    Ok(toml::from_slice(&file)?)
}

// Acceptable for initialization
let sdl_context = sdl2::init().expect("Failed to initialize SDL2");
```

### Types

- Use explicit type annotations for public APIs
- Prefer primitive types (`i32`, `f32`) over aliases
- Use `usize`/`isize` for indexing and collections
- Document generic bounds clearly

### Structs & Traits

```rust
// Use #[derive(...)] for standard traits when possible
#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    x: f32,
    y: f32,
}

// Group related fields together
struct Player {
    position: [f32; 2],  // x, y coordinates
    velocity: [f32; 2],  // vx, vy
    health: f32,
    weapon: Option<Weapon>,
}
```

### Formatting

- Run `cargo fmt` before committing
- Max line length: 100 characters (default rustfmt)
- Use 4 spaces for indentation
- Add trailing commas in multi-line expressions

### Comments

- Use `//` for single-line comments
- Use `// TODO:` for items needing future work
- Use `// NOTE:` for important observations
- Document public functions with doc comments (`///`)

### Performance Considerations

- Prefer stack allocation over heap (`[f32; 2]` over `Vec<f32>` for small arrays)
- Use `#[inline]` for small, frequently called functions
- Clone only when necessary; prefer references

### SDL2 Specific

- Initialize SDL2 subsystems explicitly before use
- Handle video initialization failures gracefully
- Clean up resources (textures, surfaces) when no longer needed

## Project Structure

```
src/
├── main.rs      # Entry point, module declarations
└── player.rs    # Player entity, physics, traits
```

## Current Modules

- `player`: Contains `Entity<W>` struct with physics (velocity, gravity, friction), weapon trait system, and damage types

## Testing Strategy

- Unit tests within the same file using `#[cfg(test)]` module
- Integration tests in `tests/` directory
- Run tests frequently during development

## Working with this Project

1. Run `cargo build` after adding new dependencies
2. Always run `cargo fmt` and `cargo clippy` before committing
3. Test single features with `cargo run` to verify gameplay
4. Keep the physics constants (`TIMESTEP`, gravity) as tunable parameters
