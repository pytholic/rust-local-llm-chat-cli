//! Tests the library through its public items.

use local_llm_chat::read_answer;

/// A full stream gives the joined answer text.
#[test]
fn read_answer_joins_a_full_stream() {
    let stream = concat!(
        r#"data: {"choices":[{"delta":{"content":"Hello"}}]}"#,
        "\n\n",
        r#"data: {"choices":[{"delta":{"content":", "}}]}"#,
        "\n\n",
        r#"data: {"choices":[{"delta":{"content":"world"}}]}"#,
        "\n\n",
        "data: [DONE]\n\n",
    );

    let answer = read_answer(stream.as_bytes()).unwrap();

    assert_eq!(answer, "Hello, world");
}
