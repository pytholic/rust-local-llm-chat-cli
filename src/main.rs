//! Terminal chat with a local language model.

use clap::Parser;
use local_llm_chat::{
    Message, Role, UserInput, build_request, parse_user_input, read_answer, server_error_message,
};
use std::error::Error;
use std::io::{self, BufReader, Write}; // Write gives you flush()

#[derive(Parser, Debug)]
struct Args {
    /// The model to use for the chat.
    #[arg(long, default_value = "unsloth/gemma-4-E2B-it-GGUF:Q4_K_M")]
    model: String,
    /// The URL of the local language model server.
    #[arg(long, default_value = "http://localhost:8099")]
    url: String,
}

/// Runs the chat program and reports any error.
fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

/// Chats with the model until the user quits.
fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    println!("Starting chat with model: {}", args.model);
    println!("Using server URL: {}", args.url);

    let client = reqwest::blocking::Client::builder().timeout(None).build()?;

    let mut history = vec![Message {
        role: Role::System,
        content: "You are a helpful assistant.".to_string(),
    }];

    println!("Chat started. Type /exit or press Ctrl-D to quit.");

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }

        match parse_user_input(&line) {
            UserInput::Exit => break,
            UserInput::Empty => continue,
            UserInput::Text(user_text) => {
                history.push(Message {
                    role: Role::User,
                    content: user_text,
                });
            }
        }

        let body = build_request(&args.model, &history);
        let res = match client
            .post(format!("{}/v1/chat/completions", args.url))
            .json(&body)
            .send()
        {
            Ok(res) => res,
            Err(error) if error.is_connect() => {
                return Err(format!("cannot reach the server at {}", args.url).into());
            }
            Err(error) => return Err(error.into()),
        };

        let status = res.status();
        if !status.is_success() {
            let body = res.text()?;
            let message = server_error_message(&body);
            return Err(format!("server: {message}").into());
        }

        let reader = BufReader::new(res);
        let answer = read_answer(reader)?;
        println!();

        // Add the assistant's answer to the history for context in future messages.
        history.push(Message {
            role: Role::Assistant,
            content: answer,
        });
    }

    println!("\nGoodbye!");
    Ok(())
}
