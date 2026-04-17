# Linens Spec

## Overview

Linens is a workspace reset and startup tool for developers.

It helps you begin work with intention by preparing your environment—terminal, editor, processes, and project context—in one command.

Linens is not about managing tmux.

It is about answering a simple question:

> What does “starting work on this project” mean for me?

And then doing that reliably, every time.

---

## Product Vision

Linens is a **workspace ritual tool**.

It gives developers a clean, repeatable way to:

- reset their environment
- restore a known-good working state
- capture improvements to that state over time

The experience should feel like:

- laying down what’s messy
- washing up
- starting the day fresh

---

## Core Concept

A **workspace** is everything required to begin working on a project.

This may include:

- terminal windows (Ghostty, iTerm, tmux, etc.)
- editor sessions (Neovim or other)
- long-running processes (servers, watchers)
- working directories
- supporting commands (logs, git, tests)

Linens orchestrates these pieces without forcing a single tool like tmux.

---

## Problem

Starting work is often inconsistent and repetitive.

Developers frequently:

- open the same project
- start the same processes
- create the same terminal layout
- reorient themselves to context

This process is manual, fragile, and mentally taxing.

Existing tools often:

- focus too heavily on configuration
- are tied to a single tool (e.g. tmux)
- do not support capturing real workflows

---

## Goals

### Primary goals

- provide a one-command “start working” experience
- support resetting and restoring workspaces
- allow capturing real workflows into config
- remain simple and fast
- feel calm and predictable

### Secondary goals

- support multiple terminal backends (tmux, Ghostty, etc.)
- integrate naturally with Neovim workflows
- enable project discovery over time

### Non-goals (v1)

- deep integration with every terminal emulator
- complex layout DSLs
- full IDE replacement
- distributed or multi-user workflows

---

## Command Surface

The CLI should feel human and intentional.

```bash
linens start [project]
linens reset [project]
linens capture
linens doctor
linens version
```

---

### `linens start [project]`

Prepares and starts a workspace.

Behavior:

- resolves project configuration (if present)
- optionally resets existing workspace state
- launches terminal sessions (tmux, direct shell, etc.)
- opens editor if configured
- starts defined processes
- attaches or focuses appropriate window/session

If no config exists:

- infer a minimal default (open terminal in repo, optionally open editor)

Examples:

```bash
linens start
linens start burton
linens start --fresh
linens start --detached
```

---

### `linens reset [project]`

Cleans up the current workspace.

Behavior:

- stops known processes
- kills managed sessions (tmux or otherwise)
- removes temporary state

This should feel safe and predictable.

Examples:

```bash
linens reset
linens reset burton
linens reset --yes
```

---

### `linens capture`

Captures the current working environment into a config file.

Behavior:

- inspects current workspace (tmux if present, shell context otherwise)
- extracts structure (windows, directories, commands)
- writes a starter `linens.toml`
- uses placeholders when uncertain

Examples:

```bash
linens capture
linens capture --output linens.toml
```

---

### `linens doctor`

Checks system readiness.

Behavior:

- verifies terminal tooling (tmux, shell)
- checks config validity
- prints actionable diagnostics

---

## Configuration

Linens uses a simple TOML configuration file.

Default lookup order:

1. `./linens.toml`
2. `./.linens.toml`
3. explicit `--file`

---

## Configuration Philosophy

- human-readable
- minimal
- no unnecessary abstraction
- reflects real workflows, not theoretical ones

---

## Example Config

```toml
[workspace]
name = "burton"
root = "~/code/burton"
startup = "editor"

[[task]]
name = "editor"
dir = "."
run = ["nvim ."]

[[task]]
name = "server"
dir = "."
run = ["just dev"]

[[task]]
name = "backend"
dir = "."
run = ["cargo watch -x run"]

[[task]]
name = "git"
dir = "."
run = ["git status", "git log --oneline"]
```

---

## Core Abstractions

### Workspace

- top-level unit
- maps to a project
- may map to a tmux session, multiple terminal windows, or both

### Task

- a unit of work within a workspace
- defines commands to run
- may map to a pane, window, or process

---

## Execution Model (v1)

Linens should support a simple execution model:

- one workspace per config
- tasks executed in order
- each task runs one or more commands
- execution backend determines how tasks are displayed (tmux, shell, etc.)

---

## Execution Backends

Linens should abstract execution so it is not tied to tmux.

### Possible backends

- tmux (default for advanced workflows)
- direct shell execution
- terminal app spawning (Ghostty, iTerm, etc.)

V1 can prioritize tmux internally while keeping the abstraction boundary clean.

---

## Capture Strategy

`linens capture` is a key feature.

### Should capture

- working directories
- running commands (when inferable)
- window/task structure

### Should not

- invent commands
- overfit to transient processes

### Example output

```toml
[workspace]
name = "burton"
root = "/Users/charlie/code/burton"

[[task]]
name = "editor"
dir = "."
run = ["# replace with your editor command"]
```

---

## UX Principles

Linens should feel:

- calm
- fast
- predictable
- quiet when successful
- clear when failing

---

## Architecture

Keep implementation modular and small.

```text
src/
	main.rs
	cli.rs
	config.rs
	execution/
		tmux.rs
		shell.rs
	capture.rs
	doctor.rs
	error.rs
```

---

## Internal Model

```rust
struct Workspace {
	name: String,
	root: PathBuf,
	tasks: Vec<Task>,
}

struct Task {
	name: String,
	dir: Option<PathBuf>,
	run: Vec<String>,
}
```

---

## Milestones

### Milestone 1

- CLI (`start`, `reset`, `capture`)
- basic config parsing

### Milestone 2

- tmux backend
- workspace creation

### Milestone 3

- capture implementation

### Milestone 4

- diagnostics and polish

---

## Success Criteria (v1)

Linens is successful if a developer can:

- run `linens start` in a repo
- get a usable working environment
- capture that environment with `linens capture`
- reliably reset it with `linens reset`

---

## One-Line Definition

Linens is a CLI for resetting and starting developer workspaces with intention.

