# local-llm-chat

A terminal chat with a local language model, written in Rust. It uses `llama-server` from [llama.cpp](https://github.com/ggml-org/llama.cpp).

## Features

- The answer prints piece by piece.
- The chat keeps the history, so the model remembers earlier messages.
- You can select the model and the server address.
- An error shows one clear line.

## Requirements

- Rust with edition 2024 support. Tested with Rust 1.100.0.
- `llama-server` from llama.cpp.
- A downloaded model.

## Quick start

1. Download the default model. Run this command once, then stop the server with Ctrl-C.

   ```sh
   llama-server -hf unsloth/gemma-4-E2B-it-GGUF:Q4_K_M --port 8099
   ```

2. Start the server in one terminal. It loads the model that the chat asks for.

   ```sh
   llama-server --port 8099 -c 8192 --models-max 1
   ```

3. Start the chat in a second terminal.

   ```sh
   cargo run
   ```

## Usage

Type a message and press Enter. Type `/exit` or press Ctrl-D to quit.

| Flag | Purpose | Default |
| --- | --- | --- |
| `--model` | Name of a downloaded model | `unsloth/gemma-4-E2B-it-GGUF:Q4_K_M` |
| `--url` | Address of the server | `http://localhost:8099` |

Put the flags after `--`:

```sh
cargo run -- --model unsloth/gemma-4-E4B-it-GGUF:Q4_K_M
```

The server flags:

| Flag | Purpose |
| --- | --- |
| `--port 8099` | Matches the default `--url` of the chat |
| `-c 8192` | Sets the context size in tokens |
| `--models-max 1` | Keeps one model in memory |

## Project structure

```text
.
├── Cargo.toml
├── src
│   ├── lib.rs      # Types, parsing, request body, unit tests
│   └── main.rs     # Flags, chat loop, network, error output
└── tests
    └── stream.rs   # Integration test
```

## Libraries

| Library | Purpose |
| --- | --- |
| [`clap`](https://docs.rs/clap) | Reads the command-line flags |
| [`reqwest`](https://docs.rs/reqwest) | Sends HTTP requests (blocking client) |
| [`serde`](https://docs.rs/serde) | Converts Rust types to and from data formats |
| [`serde_json`](https://docs.rs/serde_json) | Reads and writes JSON |

## Development

```sh
cargo test                     # run all tests
cargo clippy --all-targets     # check the code
cargo fmt                      # format the code
```

The tests do not need a server.

## Limits

- The history only grows. A very long chat fills the context, and the server rejects the request. Start a new chat.
- The program has no async code, terminal UI, tools, or saved chats.

## What I learned

Structs hold data that belongs together, such as a message with its role and content. Enums list the possible cases, such as the types of stream events. The `match` statement makes me handle each case.

Ownership controls who keeps the data. The request builder only borrows the chat history. Each new message moves into the history.

Functions that can fail return a `Result`. The `?` operator sends an error to the caller. The `main` function prints one clear message. Some code handles errors directly, for example with a fallback text. I use `unwrap()` only in tests.

Two libraries remove repetitive work. `clap` reads command-line flags. `serde` converts Rust data to JSON and back. Small functions without network access are easy to test.
