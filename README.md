[English](README.md) | [Русский](README.ru.md)

# rcopy — Learn Rust by Building

**Project 02 — File I/O and Systems Programming**

rcopy is a small command-line file copying utility built as a Project-Based Learning (PBL) exercise.

The goal is not to recreate the entire Unix `cp` utility or copy an existing implementation. The goal is to build your own program while developing a deeper understanding of Rust and systems programming with an AI tutor.

Previous project: [rkv — Learn Rust by Building](https://github.com/KlavikBB/rkv).

## What you will learn

- Command-line argument processing
- Filesystem operations and file handles
- Stack and heap memory
- Buffered and streaming I/O
- Ownership and resource management
- Slices and byte sequences
- Traits and generics
- Read and Write contracts
- Partial reads and writes
- Error propagation and interrupted operations
- Flushing and file synchronization
- Unit testing and fault injection
- Idiomatic Rust and Clippy

## Features

- Copies text and binary files
- Uses a fixed-size 10,000-byte buffer
- Does not load the entire file into memory
- Refuses to overwrite existing destination files
- Handles partial reads and writes
- Retries interrupted read operations
- Attempts to remove incomplete destination files after I/O failures
- Flushes output and synchronizes the destination file before reporting success
- Includes 12 unit tests
- Uses only the Rust standard library
- Contains no unsafe Rust

## Build and run

Requirements: Rust stable with Rust 2024 edition support and Cargo.

Build:

```bash
cargo build --release
```

Copy a file:

```bash
cargo run -- input.txt output.txt
```

Copy a binary file:

```bash
cargo run -- image.png image-copy.png
```

The destination file must not already exist.

## Testing

```bash
cargo test
```

Code quality checks:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Project structure

```text
rcopy/
├── src/
│   ├── main.rs
│   └── tests.rs
├── Cargo.toml
├── Cargo.lock
├── README.md
├── README.ru.md
├── TUTOR_RULES.md
├── MILESTONES.md
├── PROJECT_CONTEXT.md
└── LICENSE
```

## Getting started with Project-Based Learning

1. Install Rust stable and Cargo.
2. Create a new Project in ChatGPT or configure another AI tutor.
3. Copy [TUTOR_RULES.md](TUTOR_RULES.md) into your tutor's instructions.
4. Add [MILESTONES.md](MILESTONES.md) and [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md) as reference material.
5. Create your own empty Cargo project.
6. Ask your AI tutor for the first milestone.

**Important:** Do not ask AI to write Rust code for you. The purpose is to develop independent problem-solving skills.

## How learning works

Your AI tutor introduces one small milestone at a time.

You implement it, run the compiler, investigate errors, test your assumptions, and submit your work for review.

The tutor explains concepts and provides progressive hints without generating ready-made solutions.

A milestone is complete when you understand why your implementation works, not merely when it compiles.

## Reference implementation

This repository contains the completed implementation and its Git history.

Explore the commit history to understand how the project evolved from basic filesystem operations to generic, tested I/O logic.

Avoid reading ahead if you want to solve the exercises independently.

## Limitations

rcopy is an educational utility, not a production replacement for Unix `cp`.

It does not support recursive directory copying, overwriting existing files, or preserving file permissions and timestamps.

Cleanup is best effort. An interrupted process or a failed cleanup operation may leave an incomplete destination file.

File synchronization does not provide an unconditional guarantee against every possible storage or system failure.

## License

MIT — see [LICENSE](LICENSE).

## Philosophy

**Build first. Understand deeply. Use AI as a teacher, not a code generator.**
