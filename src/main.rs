//! Terminal chat with a local language model.

use clap::Parser;
use serde::Serialize;

#[derive(Parser, Debug)]
struct Args {
    /// The model to use for the chat.
    #[arg(long, default_value = "unsloth/gemma-4-E2B-it-GGUF:Q4_K_M")]
    model: String,
    /// The URL of the local language model server.
    #[arg(long, default_value = "http://localhost:8099")]
    url: String,
}

#[derive(Serialize, Debug)]
struct Message {
    role: Role,
    content: String,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Role {
    System,
    User,
    Assistant,
}

/// Runs the chat program.
fn main() {
    let args = Args::parse();
    println!("Starting chat with model: {}", args.model);
    println!("Using server URL: {}", args.url);

    // Here you would add the logic to connect to the local language model server
    // and handle the chat interactions.
}

fn build_request(model: &str, history: &[Message]) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "messages": history,
        "stream": true,
        "reasoning_effort": "none"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_keeps_message_order_and_roles() {
        let history = [
            Message {
                role: Role::User,
                content: "Hello".to_string(),
            },
            Message {
                role: Role::Assistant,
                content: "Hi there!".to_string(),
            },
        ];
        let request = build_request("test-model", &history);
        assert_eq!(
            request["messages"],
            serde_json::json!([
                { "role": "user", "content": "Hello" },
                { "role": "assistant", "content": "Hi there!" }
            ])
        );
    }
}
