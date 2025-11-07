# ai-cli

`ai-cli` is a highly configurable, command-line interface for interacting with various AI providers. It is designed to be flexible and powerful, allowing you to define custom "agents" and manage provider settings on a global or per-project basis.

This project is currently in the early stages of development. See [PLAN.md](PLAN.md) for the full feature roadmap.

## Features

*   **Hierarchical Configuration:** Merge settings from a global config (`~/.config/ai-cli/`) and project-specific files (`.ai-cli.toml`).
*   **Agent Definitions:** Create and use custom "agents" with pre-defined prompts and provider settings.
*   **Generic Provider Support:** Interact with any AI provider through a generic HTTP interface.

## Installation

(Instructions to be added once the project is further along)

```bash
# Example of future installation
cargo install ai-cli
```

## Usage

(Examples to be added as features are implemented)

### Ad-hoc Prompt

```bash
ai-cli "What is the capital of France?"
```

### Using a Configured Agent

```bash
ai-cli agent summarize "<long text to summarize>"
```
