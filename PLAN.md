# Project Plan: ai-cli

This document outlines the development plan for the `ai-cli` command-line application.

## Core Architecture Philosophy

*   **Configuration is King:** The application's behavior will be primarily driven by TOML configuration files, not hardcoded logic.
*   **Layered Configuration:** Implement hierarchical config loading, allowing project-specific settings to override global defaults.
*   **Generic Interfaces:** Keep the core logic for handling providers and agents generic to allow for easy expansion.

---

## Phase 1: The Foundation - Configuration & CLI

This phase focuses on building the non-negotiable core: the configuration system and the basic command-line interface.

1.  **Hierarchical Configuration Loading:**
    *   **Goal:** Load and merge configuration from multiple locations.
    *   **Implementation:**
        *   Define an `ai-cli.toml` file format.
        *   Use `serde` and `toml` crates to deserialize these files into Rust structs.
        *   Create a function to load and merge configs in this order (later files override earlier ones):
            1.  **Global Config:** `~/.config/ai-cli/config.toml` (requires `dirs-next` crate).
            2.  **Project Config (Bubbling Up):** Search upwards from the current directory for `.ai-cli.toml`.
    *   **Crates:** `serde`, `toml`, `dirs-next`.

2.  **CLI Structure:**
    *   **Goal:** Define the initial command-line arguments.
    *   **Implementation:**
        *   Use `clap` to define the basic structure: `ai-cli [OPTIONS] [PROMPT]`.
        *   Implement a `--dry-run` flag to print the merged configuration and the final request payload without sending it, for debugging purposes.
    *   **Crates:** `clap`.

---

## Phase 2: First Contact - Making the API Call

This phase is about making a real request to an AI provider and getting a response.

1.  **Provider & Agent Structs:**
    *   **Goal:** Model the configuration in Rust.
    *   **Implementation:** Define `structs` for `Provider` and `Agent` in the config module. These will be deserialized from the TOML files.

2.  **Generic HTTP Request:**
    *   **Goal:** Send a prompt to the configured default provider.
    *   **Implementation:**
        *   Use `reqwest` to create a function that takes the merged `Config` and the user's `PROMPT`.
        *   Identify the correct provider and retrieve its details (URL, API key, model).
        *   Construct a JSON payload (initially hardcoded for a common provider like OpenAI).
        *   Send the request and print the parsed text response to the console.
    *   **Crates:** `reqwest`, `serde_json`.

---

## Phase 3: Unleashing the Agents

This phase implements the "agent" and "project" concepts.

1.  **Agent Selection:**
    *   **Goal:** Allow the user to invoke a configured agent.
    *   **Implementation:**
        *   Enhance the CLI with an `agent` subcommand: `ai-cli agent <AGENT_NAME> [ADDITIONAL_PROMPT]`.
        *   The logic will find the agent, combine its pre-defined prompt with any additional user prompt, and use the correct provider.

2.  **"Project" Workflow:**
    *   **Goal:** Support project-specific configurations.
    *   **Implementation:** This is handled by the Phase 1 design. A "project" is any directory containing an `.ai-cli.toml` file. The bubbling-up config loader will automatically handle this.

---

## Future Phases (Expansion Ideas)

*   **Streaming Responses:** Use `reqwest`'s streaming capabilities to print the response token-by-token.
*   **Dynamic Payloads:** Make the request/response JSON structure configurable in the TOML file to easily support new providers.
*   **Tool/Function Calling:** Expand agent definitions to include tools that the AI can use, creating a more complex interaction loop.
*   **Conversation History:** Add flags and logic to manage conversational context between calls.
*   **Interactive Mode:** A REPL-style mode for continuous conversation.

## User Notes

*   Keep provider access as generic as possible (e.g., plain HTTP calls with `reqwest`) rather than using provider-specific libraries.
*   Follow the standard Rust application structure: a minimal `main.rs` that calls into a more comprehensive `lib.rs`.
