# local-llm-chat

A small Rust CLI for chatting with a local LLM through llama.cpp.

**Work in progress:** you can chat with the model, which streams its answers and remembers the conversation. Type `/exit` or press Ctrl-D to quit.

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
