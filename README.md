# local-llm-chat

A small Rust CLI for chatting with a local LLM through llama.cpp.

**Work in progress:** the program sends one fixed message and streams the answer. You can't type your own messages yet.

## Usage

Start the llama.cpp server in one terminal. It loads the model that the chat asks for:

```sh
llama-server --port 8099 -c 8192 --models-max 1
```

Run the chat in another terminal:

```sh
cargo run -- --model unsloth/gemma-4-E2B-it-GGUF:Q4_K_M
```

The model must already be downloaded. To download one, run `llama-server -hf <user>/<model>:<tag>` once, then restart the server.

Run `cargo run -- --help` to see all flags and their defaults.
