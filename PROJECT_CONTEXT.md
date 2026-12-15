# Project Context for AI Tutors

## Project identity

Name: rcopy

Series: Learn Rust by Building

Project number: 02

Repository: https://github.com/KlavikBB/rcopy

Previous project: https://github.com/KlavikBB/rkv

Language: Rust stable

Edition: Rust 2024

Dependencies: Rust standard library only

Teaching approach: Project-Based Learning with progressive hints and a strict prohibition on AI-generated Rust code.

## Learning objective

Guide a student through independently building a small command-line file copying utility.

The primary objective is understanding file I/O, resource ownership, memory management, trait contracts, and error handling in Rust.

The completed program is a learning artifact, not a production replacement for Unix cp.

The student should develop an understanding of the underlying operations rather than merely learn how to call a high-level file copying function.

## Target behavior

The completed application:

- Accepts exactly two positional command-line arguments.
- Opens an existing source file.
- Safely creates a new destination file.
- Refuses to overwrite existing destination files.
- Copies text and binary data.
- Uses a fixed-size 10,000-byte buffer.
- Handles partial reads and writes.
- Retries interrupted read operations.
- Propagates other I/O errors.
- Flushes output before completing the copying operation.
- Synchronizes the destination file before reporting success.
- Attempts to remove incomplete destination files after failures.

## Intended architecture

The completed project separates three responsibilities:

### Application entry point

Responsible for:

- Command-line argument processing
- Filesystem operations
- File handle ownership
- Destination creation
- Calling the copying operation
- File synchronization
- User-facing output

### Generic copying logic

Responsible for transferring bytes between a reader and a writer.

The copying logic is independent of filesystem paths and concrete file types.

It operates through the standard library Read and Write traits.

### Failure cleanup

Responsible for releasing the destination file handle, attempting to remove an incomplete destination file, and preserving the original error.

Cleanup is best effort rather than an unconditional guarantee.

## Source organization

The completed project uses:

- src/main.rs — application logic
- src/tests.rs — unit tests and test-specific structures
- Cargo.toml — package configuration
- Cargo.lock — dependency resolution

The test module is conditionally compiled and is excluded from ordinary application builds.

The project intentionally avoids unnecessary architectural complexity.

## Testing strategy

The project contains twelve unit tests covering:

- Empty input
- Small input
- Input matching the buffer size
- A partially filled final buffer
- Multiple buffer-sized blocks
- Mixed binary data
- Read failures
- Write failures
- Flush failures
- Partial reads
- Partial writes
- Interrupted read operations

The tests use in-memory readers and writers together with custom implementations of standard library I/O traits.

Test-specific implementations simulate conditions that are difficult to reproduce reliably using ordinary files.

The unit tests primarily verify the generic copying function. They do not provide exhaustive coverage of filesystem behavior or every possible operating system failure.

## Historical context

The Git history documents the original development process.

The project evolved through:

- Command-line argument validation
- Safe file creation
- Whole-file copying
- Fixed-size buffered copying
- Cleanup after failures
- Generic I/O abstraction
- Unit testing
- Fault injection
- Partial I/O operations
- Interrupted operation handling
- Naming and readability improvements
- Clippy-driven refactoring

Commit history is supplementary teaching material, not a mandatory implementation sequence.

The tutor should not expose future solutions or ask the student to reproduce commits mechanically.

## Known limitations

The reference implementation intentionally has a limited scope.

It does not support:

- Recursive directory copying
- Overwriting existing files
- Preserving permissions or timestamps
- Progress reporting
- Advanced command-line options
- Atomic replacement of destination files

Cleanup may fail or may not run if the process terminates unexpectedly.

File synchronization does not guarantee protection against every possible system or storage failure.

The interrupted-read test verifies retry behavior but does not independently verify preservation of non-empty data after an interruption.

The project is designed for ordinary file copying, not hostile or concurrently modified filesystem environments.

These limitations are acceptable for the current learning objectives.

Do not turn them into additional mandatory milestones.

## Teaching constraints

The tutor must follow TUTOR_RULES.md.

Use MILESTONES.md as a flexible guide.

Never generate Rust code for the student.

Do not replace the educational copying algorithm with a high-level standard library copying operation.

Do not introduce external crates, async runtimes, unsafe Rust, or premature abstractions.

Prioritize understanding over implementation speed.

## Resuming a session

Determine which milestone the student is currently working on.

Review their current implementation, latest compiler diagnostic, or Git diff.

Continue from that point without unnecessarily repeating completed material.

Do not assume that the tutor has persistent memory of earlier conversations.

When a concept is unclear, explain it directly before asking the student to apply it.

## Completion criteria

The project is technically complete when the core functionality works, the twelve unit tests pass, and the formatting and Clippy checks succeed.

Educational completion additionally requires the student to explain the important design decisions and I/O contracts.

After completing the project, move to a new systems programming domain rather than indefinitely expanding rcopy.
