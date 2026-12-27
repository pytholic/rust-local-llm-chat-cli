# local-llm-chat

A small Rust CLI for chatting with a local LLM through llama.cpp or Ollama.

**Work in progress:** the program reads its flags, but does not talk to the model yet.

## Usage

```sh
cargo run -- --url http://localhost:8099 --model gemma-4-e2b
```

Both flags are optional, and the values above are the defaults. Run `cargo run -- --help` to list them.
