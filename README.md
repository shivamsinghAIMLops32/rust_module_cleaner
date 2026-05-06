# Rust Module Cleaner

A blazing fast Rust CLI tool to hunt down and clean up old `node_modules` folders, reclaiming precious disk space. It works by checking the `package.json` modification date to ensure it only deletes dependencies from dormant projects.

## Features

- **Safe by Default**: Runs in `DRY RUN` mode unless explicitly told otherwise.
- **Smart Detection**: Only flags a `node_modules` folder if it sits next to a valid `package.json`.
- **Age Checking**: Ignores recently active projects. By default, it targets projects unmodified for over 40 days.
- **Optimized Scanning**: Skips recursing into `.git` and `node_modules` folders to save time.

## Usage

To use the tool, you need to provide a base path to scan.

### Dry Run (Safe Mode)

By default, the script will just tell you what it _would_ delete, without touching any files:

```bash
cargo run -- ./my_projects
```

_(Replace `./my_projects` with your target directory, e.g., `.` or `~/Documents`)_

### Force Run (Actually Delete)

When you are ready to reclaim space, append the `--force` flag:

```bash
cargo run -- ./my_projects --force
```

## Configuration

To change the age threshold, edit the configuration constant in `src/main.rs`:

```rust
const MAX_AGE_DAYS: u64 = 40; // Change this to your preferred number of days
```
