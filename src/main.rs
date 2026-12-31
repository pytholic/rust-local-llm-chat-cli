//! Terminal chat with a local language model.
//!
//! JSON exchanged with `llama-server` at `POST /v1/chat/completions`,
//! with unused response fields removed.
//!
//! Request:
//!
//! ```text
//! {"model": "unsloth/gemma-4-E2B-it-GGUF:Q4_K_M",
//!  "messages": [{"role": "user", "content": "Say hi"}],
//!  "stream": true,
//!  "reasoning_effort": "none"}
//! ```
//!
//! Response stream, with a blank line after each event:
//!
//! ```text
//! data: {"choices":[{"delta":{"role":"assistant","content":null}}]}
//! data: {"choices":[{"delta":{"content":"Hi"}}]}
//! data: {"choices":[{"finish_reason":"stop","delta":{}}]}
//! data: [DONE]
//! ```

use clap::Parser;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::io::{self, BufRead, BufReader, Write}; // Write gives you flush()

/// The line that ends a response stream.
const DONE_LINE: &str = "data: [DONE]";
const INCOMPLETE_STR_ERROR_MSG: &str = "Stream ended without a [DONE] line";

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

#[derive(Debug, PartialEq)]
enum StreamEvent {
    Text(String),
    Done,
    Skip,
}

#[derive(Debug, PartialEq)]
enum UserInput {
    Text(String),
    Exit,
    Empty,
}

/// The new part of the answer.
#[derive(Deserialize, Debug)]
struct Delta {
    /// New answer text. Can be null or missing.
    content: Option<String>,
}

/// One entry of the `choices` list.
#[derive(Deserialize, Debug)]
struct Choice {
    delta: Delta,
}

/// The JSON of one stream line.
#[derive(Deserialize, Debug)]
struct Chunk {
    choices: Vec<Choice>,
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

/// Builds the request body for a streamed chat completion.
fn build_request(model: &str, history: &[Message]) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "messages": history,
        "stream": true,
        "reasoning_effort": "none"
    })
}

/// Prints a streamed answer and returns its full text.
///
/// # Errors
///
/// Returns any kind of error (`Box<dyn Error>`): reading, parsing or printing
/// can fail, and the stream can end before `[DONE]`.
fn read_answer(reader: impl BufRead) -> Result<String, Box<dyn Error>> {
    let mut answer = String::new();
    for line in reader.lines() {
        match parse_stream_line(&line?)? {
            StreamEvent::Text(text) => {
                print!("{text}");
                io::stdout().flush()?;
                answer.push_str(&text)
            }
            StreamEvent::Done => return Ok(answer),
            StreamEvent::Skip => {}
        }
    }
    Err(INCOMPLETE_STR_ERROR_MSG.into())
}

/// Turns one line of the response stream into an event.
fn parse_stream_line(line: &str) -> Result<StreamEvent, serde_json::Error> {
    match line {
        "" => Ok(StreamEvent::Skip),
        DONE_LINE => Ok(StreamEvent::Done),
        _ => {
            // Only `data:` lines carry JSON; skip others, such as pings.
            let Some(json_str) = line.strip_prefix("data: ") else {
                return Ok(StreamEvent::Skip);
            };
            let chunk: Chunk = serde_json::from_str(json_str)?;

            let first_choice = chunk.choices.first();
            match first_choice {
                Some(choice) => match &choice.delta.content {
                    Some(content) => Ok(StreamEvent::Text(content.clone())),
                    None => Ok(StreamEvent::Skip),
                },
                None => Ok(StreamEvent::Skip),
            }
        }
    }
}

fn parse_user_input(line: &str) -> UserInput {
    match line.trim() {
        "" => UserInput::Empty,
        "/exit" => UserInput::Exit,
        text => UserInput::Text(text.to_string()),
    }
}

/// Returns the message in a server error body, or the body unchanged.
fn server_error_message(body: &str) -> String {
    #[derive(Deserialize)]
    struct ErrorResponse {
        error: ServerError,
    }

    #[derive(Deserialize)]
    struct ServerError {
        message: String,
    }

    match serde_json::from_str::<ErrorResponse>(body) {
        Ok(err_response) => err_response.error.message,
        Err(_) => body.to_string(),
    }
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
        assert_eq!(request["stream"], true);
        assert_eq!(request["reasoning_effort"], "none");
    }

    #[test]
    fn parse_stream_line_handles_non_generation_lines() {
        assert_eq!(parse_stream_line("").unwrap(), StreamEvent::Skip);
        assert_eq!(parse_stream_line(": ping").unwrap(), StreamEvent::Skip);
        assert_eq!(
            parse_stream_line("data: [DONE]").unwrap(),
            StreamEvent::Done
        );
    }

    #[test]
    fn parse_stream_line_returns_content_as_text() {
        let line = r#"data: {"choices":[{"delta":{"content":"Hello"}}]}"#;
        assert_eq!(
            parse_stream_line(line).unwrap(),
            StreamEvent::Text("Hello".to_string())
        );
    }

    #[test]
    fn parse_stream_line_skips_chunks_without_content() {
        let null_content = r#"data: {"choices":[{"delta":{"content":null}}]}"#;
        let empty_delta = r#"data: {"choices":[{"delta":{}}]}"#;
        assert_eq!(parse_stream_line(null_content).unwrap(), StreamEvent::Skip);
        assert_eq!(parse_stream_line(empty_delta).unwrap(), StreamEvent::Skip);
    }

    #[test]
    fn parse_stream_line_rejects_bad_json() {
        assert!(parse_stream_line("data: {oops").is_err());
    }

    #[test]
    fn read_answer_joins_text_events() {
        let input = concat!(
            r#"data: {"choices":[{"delta":{"content":"Hel"}}]}"#,
            "\n\n",
            r#"data: {"choices":[{"delta":{"content":"lo"}}]}"#,
            "\n\n",
            "data: [DONE]\n\n",
        );
        let answer = read_answer(input.as_bytes()).unwrap();
        assert_eq!(answer, "Hello");
    }

    #[test]
    fn read_answer_fails_without_done() {
        let input = concat!(
            r#"data: {"choices":[{"delta":{"content":"Hello"}}]}"#,
            "\n\n",
        );
        let error = read_answer(input.as_bytes()).unwrap_err();
        assert_eq!(error.to_string(), INCOMPLETE_STR_ERROR_MSG);
    }

    #[test]
    fn parse_user_input_recognizes_exit_empty_and_text() {
        assert_eq!(parse_user_input("   "), UserInput::Empty);
        assert_eq!(parse_user_input("/exit\n"), UserInput::Exit);
        assert_eq!(parse_user_input("hi\n"), UserInput::Text("hi".to_string()));
    }

    #[test]
    fn server_error_message_returns_error_text() {
        let body = r#"{"error":{"message":"Loading model","type":"unavailable_error","code":503}}"#;
        assert_eq!(server_error_message(body), "Loading model");
    }

    #[test]
    fn server_error_message_keeps_non_json_body() {
        assert_eq!(server_error_message("not json"), "not json");
    }

    #[test]
    fn server_error_message_keeps_json_without_error_field() {
        let body = r#"{"message":"Loading model"}"#;
        assert_eq!(server_error_message(body), body);
    }
}
