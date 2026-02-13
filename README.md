# minigrep

A command-line tool for searching text patterns in files, built in Rust. This is a simplified implementation of the classic Unix `grep` utility.

## About

`minigrep` (mini grep) allows you to search for text patterns within files directly from your terminal. It supports both case-sensitive and case-insensitive searching, making it a practical tool for quickly finding specific content in text files.

**grep** stands for **Global Regular Expression Print** - a fundamental Unix utility for pattern matching.

## Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.70 or higher recommended)
- Cargo (comes with Rust)

### Building from Source

1. Clone the repository:
```bash
git clone https://github.com/zane1502/minigrep.git
cd minigrep
```

2. Build the project:
```bash
cargo build --release
```

3. The binary will be available at `target/release/minigrep`

## Usage

### Basic Syntax

```bash
cargo run <query> <file_path>
```

or if using the compiled binary:

```bash
./minigrep <query> <file_path>
```

### Examples

**Case-sensitive search:**
```bash
cargo run searchterm poem.txt
```

**Case-insensitive search:**
```bash
IGNORE_CASE=1 cargo run searchterm poem.txt
```

On Windows (PowerShell):
```powershell
$env:IGNORE_CASE=1; cargo run searchterm poem.txt
```

On Windows (CMD):
```cmd
set IGNORE_CASE=1 && cargo run searchterm poem.txt
```

### Sample Usage

Given a file `poem.txt` with the following content:
```
I'm nobody! Who are you?
Are you nobody, too?
Then there's a pair of us - don't tell!
They'd banish us, you know.
```

Running:
```bash
cargo run nobody poem.txt
```

Output:
```
I'm nobody! Who are you?
Are you nobody, too?
```

## Configuration

### Environment Variables

- `IGNORE_CASE` - When set, enables case-insensitive searching
  - Set to any value (e.g., `1`, `true`) to enable
  - Unset or empty to disable (default behavior)

## Project Structure

```
minigrep/
├── src/
│   ├── main.rs          # Entry point and CLI logic
│   └── lib.rs           # Core search functionality
├── Cargo.toml           # Project configuration
└── README.md            # This file
```

## How It Works

1. **Argument Parsing**: Reads the search query and file path from command-line arguments
2. **File Reading**: Loads the entire file content into memory
3. **Pattern Matching**: Searches line-by-line for the query string
4. **Output**: Prints all matching lines to stdout

The search uses simple substring matching rather than full regular expressions.

## Running Tests

The project includes unit tests for both search functions:

```bash
cargo test
```

To see test output:
```bash
cargo test -- --show-output
```

## Error Handling

The program handles common errors gracefully:

- **Not enough arguments**: Displays usage help
- **File not found**: Shows clear error message
- **Invalid file path**: Reports the issue to stderr

All errors are written to stderr while results go to stdout, allowing for proper output redirection.

## Development

### Building for Development

```bash
cargo build
```

### Running with Debug Output

```bash
RUST_BACKTRACE=1 cargo run <query> <file_path>
```

