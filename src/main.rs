//! Terminal chat with a local language model.

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    /// The model to use for the chat.
    #[arg(long, default_value = "gemma-4-e2b")]
    model: String,
    /// The URL of the local language model server.
    #[arg(long, default_value = "http://localhost:8099")]
    url: String,
}
/// Runs the chat program.
fn main() {
    let args = Args::parse();
    println!("Starting chat with model: {}", args.model);
    println!("Using server URL: {}", args.url);

    // Here you would add the logic to connect to the local language model server
    // and handle the chat interactions.
}
