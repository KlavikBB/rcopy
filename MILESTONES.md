# rcopy — Learning Milestones

## Project 02 — File I/O and Systems Programming

This document describes the learning trajectory, not an implementation guide.

The AI tutor should introduce one milestone at a time and adapt the sequence to the student's progress.

## Prerequisites

The student should have a basic understanding of:

- Variables and primitive types
- Functions and control flow
- Ownership and borrowing
- String and Vec
- Option and Result
- Structs and enums
- Basic unit testing

Completing the rkv project is recommended but not required.

Previous project: https://github.com/KlavikBB/rkv

## Phase 1 — Command-line interface and filesystem

### Milestone 1 — Command-line arguments

Create a Cargo application that accepts a source file path and a destination file path.

Reject missing and excessive arguments.

Concepts: command-line arguments, iterators, Option, Result, input validation.

Completion criteria: valid arguments are accepted, and invalid argument counts produce errors.

### Milestone 2 — Open source and destination files

Open an existing source file and safely create a new destination file.

Prevent accidental overwriting of existing files.

Concepts: File, OpenOptions, file handles, filesystem paths, resource ownership.

Completion criteria: the source remains unchanged, and an existing destination cannot be overwritten.

## Phase 2 — File copying

### Milestone 3 — Read file contents

Read the source file into memory as a sequence of bytes.

Concepts: Read, Vec, heap allocation, binary data.

Completion criteria: the program can read both text and binary files.

### Milestone 4 — Write file contents

Write the previously read data into the destination file.

Concepts: Write, write_all, error propagation, byte sequences.

Completion criteria: source and destination contents are identical, including empty and binary files.

### Milestone 5 — Buffered copying

Replace whole-file allocation with a fixed-size buffer.

The program should copy files of arbitrary practical size without allocating memory proportional to file size.

Concepts: stack memory, arrays, slices, loops, byte counts, EOF, partial reads.

Completion criteria:

- Empty files are copied correctly.
- Files smaller than the buffer are copied correctly.
- Files larger than the buffer are copied correctly.
- A partially filled final buffer is handled correctly.
- Binary data is preserved.

## Phase 3 — Error handling and resource management

### Milestone 6 — Cleanup after failed copying

Handle failures during copying and file synchronization.

Attempt to remove incomplete destination files while preserving the original error.

Report success only after the required output operations have completed successfully.

Concepts: ownership, Drop, resource release, error propagation, cleanup, sync_all, durability.

Completion criteria:

- Copy failures are reported.
- Incomplete destination files are removed when possible.
- Cleanup failures do not replace the original error.
- Existing destination files remain protected.

Discuss the limitations of best-effort cleanup and file synchronization.

## Phase 4 — Generic I/O and testing

### Milestone 7.1 — Extract generic copying logic

Separate the copying algorithm from filesystem operations.

The copying function should work with different readers and writers, not only files.

Introduce unit tests using in-memory data.

Concepts: traits, generics, mutable borrowing, Cursor, separation of concerns.

Completion criteria:

- The copying function is independent of file paths.
- Filesystem responsibilities remain outside the copying function.
- Six successful copying scenarios are covered by unit tests.

### Milestone 7.2 — Test read failures

Create a test reader that simulates a read error.

Concepts: implementing traits, Error, ErrorKind, fault injection.

Completion criteria: the copying function propagates the expected read error without producing unexpected output.

### Milestone 7.3 — Test write failures

Create a test writer that simulates a write error.

Concepts: required trait methods, Write contracts, error propagation.

Completion criteria: the copying function propagates the expected write error.

### Milestone 7.4 — Handle and test flush failures

Extend the copying contract to include successful flushing of the output.

Create a test writer that accepts data but fails when flushed.

Move unit tests and test-specific structures into a separate source file.

Concepts: flush, buffered writers, trait contracts, conditional compilation, module privacy.

Completion criteria:

- Flush failures are propagated.
- Test-specific structures are excluded from ordinary builds.
- All nine unit tests pass.

### Milestone 7.5 — Partial reads

Create a stateful test reader that deliberately reads fewer bytes than the supplied buffer can hold.

Concepts: structure state, positions, slices, remaining data, Read contracts.

Completion criteria:

- The reader respects the supplied buffer capacity.
- The reader respects its artificial read limit.
- EOF is reported correctly.
- The copying function preserves all source data.
- All ten unit tests pass.

### Milestone 7.6 — Partial writes

Create a test writer that deliberately accepts only a small portion of the supplied data per write operation.

Concepts: growing collections, Write contracts, default trait methods, write_all.

Completion criteria:

- The writer reports the actual number of accepted bytes.
- The copying function handles partial writes without losing data.
- All eleven unit tests pass.

### Milestone 7.7 — Interrupted read operations

Handle interrupted read operations without prematurely terminating the copy.

Create a test reader that simulates interrupted operations before eventually reaching EOF.

Concepts: ErrorKind::Interrupted, retry, temporary I/O failures, stateful test doubles.

Completion criteria:

- Interrupted reads are retried.
- Other read errors are propagated.
- The test verifies that retry attempts actually occur.
- All twelve unit tests pass.

## Phase 5 — Code quality

### Milestone 8 — Naming and idiomatic Rust

Review variable names, function names, module boundaries, and unnecessary visibility modifiers.

Use Clippy to identify non-idiomatic constructions.

Concepts: semantic refactoring, tail expressions, unnecessary borrowing, iterators, dereferencing, compound assignment, error propagation.

Completion criteria:

- Names describe the responsibilities of values.
- Test-specific structures are private.
- Refactoring preserves existing behavior.
- Formatting checks pass.
- Clippy reports no warnings.
- All twelve unit tests pass.

## Phase 6 — Final review and publication

### Milestone 9 — Documentation

Prepare the project for publication.

Document its purpose, usage, learning objectives, limitations, and testing instructions.

Include:

- README.md
- README.ru.md
- TUTOR_RULES.md
- MILESTONES.md
- PROJECT_CONTEXT.md
- LICENSE

Completion criteria: another student can understand the project and begin their own implementation with an AI tutor.

## Final mastery review

Before completing the project, the student should be able to explain:

### Memory and ownership

- The difference between stack and heap allocation
- Why buffered copying uses bounded memory
- Who owns the source and destination file handles
- When file handles are released
- Why mutable borrowing is required for readers and writers
- The difference between copying a byte and borrowing it

### Filesystem and resource management

- What opening a file actually does
- Why safe destination creation matters
- Why cleanup is performed after a failed copy
- Why cleanup cannot be guaranteed in every failure scenario
- The difference between flush and sync_all

### I/O contracts

- What the Read trait guarantees
- What the Write trait guarantees
- Why a short read does not necessarily mean EOF
- Why write may accept fewer bytes than requested
- How write_all handles partial writes
- Why a zero-byte write can be an error
- Why interrupted operations can be retried

### Rust abstractions

- Why the copying function uses generic readers and writers
- The difference between required and provided trait methods
- Why slice lengths matter during copying
- How iterators differ from manual indexing
- Why dereferencing a borrowed byte is valid
- How conditional compilation excludes test-specific code

### Testing and correctness

- What the twelve unit tests verify
- Why artificial readers and writers are useful
- Why successful compilation does not guarantee correctness
- How silent data loss can occur
- What limitations remain in the current test suite

## Completion

The project is complete when:

- The file copying utility works as intended.
- Core I/O behavior is covered by tests.
- Formatting and Clippy checks pass.
- The student can explain the important ownership, memory, I/O, and architectural decisions.
- The repository contains sufficient documentation for independent learning.

Do not add recursive copying, concurrency, networking, async runtimes, or complex CLI features simply to extend this project.

The next project should introduce a new systems programming domain.
