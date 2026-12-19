use maf_rust::{AzureOpenAIConfig, AzureOpenAIRequestError, Message};
use tokio::sync::mpsc::error;

#[test]
fn request_body_maps_user_text_to_responses_input() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, None)
        .expect("ordinary user text should map to a request body");

    assert_eq!(
        body,
        serde_json::json!({
            "model": "learning-deployment",
            "input": [{
                "type": "message",
                "role": "user",
                "content": [{
                    "type": "input_text",
                    "text": "Hello"
                }]
            }]
        })
    );
}

#[test]
fn request_body_rejects_text_with_citation() {
    use maf_rust::{Annotation, AzureOpenAIRequestError, Content};

    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let cited_text = Content::Text {
        text: "Hello".to_string(),
        annotations: Some(vec![Annotation::citation {
            title: Some("A source".to_string()),
            url: Some("https://example.com".to_string()),
        }]),
    };

    let messages = vec![Message::from_contents(
        "user".to_string(),
        vec![cited_text],
        None,
        None,
    )];

    let result = config.build_request_body(&messages, None);

    assert!(
        matches!(result, Err(AzureOpenAIRequestError::AnnotatedText)),
        "text with a citation should be rejected"
    );
}

#[test]
fn request_body_accepts_empty_annotations() {
    use maf_rust::Content;

    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let text = Content::Text {
        text: "Hello".to_string(),
        annotations: Some(vec![]),
    };

    let messages = vec![Message::from_contents(
        "user".to_string(),
        vec![text],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, None)
        .expect("an empty annotation list should be accepted");

    assert_eq!(
        body,
        serde_json::json!({
            "model": "learning-deployment",
            "input": [{
                "type": "message",
                "role": "user",
                "content": [{
                    "type": "input_text",
                    "text": "Hello"
                }]
            }]
        })
    );
}

#[test]
fn request_body_rejects_unsupported_function_call() {
    use maf_rust::{AzureOpenAIRequestError, Content};

    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::from_contents(
        "assistant".to_string(),
        vec![
            Content::from_text("Searching".to_string()),
            Content::FunctionCall {
                call_id: "call-1".to_string(),
                name: "search".to_string(),
                arguments: Some(serde_json::json!({"query": "rust"})),
            },
        ],
        None,
        None,
    )];

    let result = config.build_request_body(&messages, None);

    assert!(
        matches!(result, Err(AzureOpenAIRequestError::UnsupportedContent)),
        "unsupported content must not be silently dropped"
    );
}

#[test]
fn request_body_includes_top_level_instructions() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, Some("Reply in uppercase."))
        .expect("user text and instructions should map successfully");

    assert_eq!(
        body,
        serde_json::json!({
            "model": "learning-deployment",
            "instructions": "Reply in uppercase.",
            "input": [{
                "type": "message",
                "role": "user",
                "content": [{
                    "type": "input_text",
                    "text": "Hello"
                }]
            }]
        })
    );
}

#[test]
fn request_body_preserves_empty_instructions() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, Some(""))
        .expect("empty instructions should be accepted");

    assert_eq!(
        body,
        serde_json::json!({
            "model": "learning-deployment",
            "instructions": "",
            "input": [{
                "type": "message",
                "role": "user",
                "content": [{
                    "type": "input_text",
                    "text": "Hello"
                }]
            }]
        })
    );
}

#[test]
fn request_body_labels_user_input_as_message() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, None)
        .expect("user text should map successfully");

    assert_eq!(body["input"][0]["type"], serde_json::json!("message"));
}

#[test]
fn request_body_maps_assistant_history_as_output_text() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![
        Message::new("user".to_string(), vec!["Hi".to_string()], None, None),
        Message::new(
            "assistant".to_string(),
            vec!["Hello".to_string()],
            None,
            None,
        ),
    ];

    let body = config
        .build_request_body(&messages, None)
        .expect("user and assistant text should map successfully");

    assert_eq!(
        body,
        serde_json::json!({
            "model": "learning-deployment",
            "input": [
                {
                    "type": "message",
                    "role": "user",
                    "content": [{
                        "type": "input_text",
                        "text": "Hi"
                    }]
                },
                {
                    "type": "message",
                    "role": "assistant",
                    "content": [{
                        "type": "output_text",
                        "text": "Hello",
                        "annotations": []
                    }]
                }
            ]
        })
    );
}

#[test]
fn request_body_rejects_system_role_in_initial_subset() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "system".to_string(),
        vec!["Use concise answers.".to_string()],
        None,
        None,
    )];

    let result = config.build_request_body(&messages, None);

    assert!(
        matches!(result, Err(AzureOpenAIRequestError::UnsupportedRole)),
        "system messages are outside this initial mapper subset"
    );
}

#[test]
fn request_body_rejects_empty_input() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let result = config.build_request_body(&[], None);

    assert!(
        matches!(result, Err(AzureOpenAIRequestError::EmptyInput)),
        "an empty request input should be rejected"
    );
}

#[test]
fn request_body_rejects_message_without_content() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::from_contents(
        "user".to_string(),
        vec![],
        None,
        None,
    )];

    let result = config.build_request_body(&messages, None);

    assert!(
        matches!(result, Err(AzureOpenAIRequestError::EmptyInput)),
        "a message with no content should not create a request by itself"
    );
}

#[test]
fn request_body_omits_empty_message_when_other_input_exists() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![
        Message::from_contents("user".to_string(), vec![], None, None),
        Message::new("user".to_string(), vec!["Hello".to_string()], None, None),
    ];

    let body = config
        .build_request_body(&messages, None)
        .expect("the nonempty message should provide valid input");

    assert_eq!(
        body,
        serde_json::json!({
            "model": "learning-deployment",
            "input": [{
                "type": "message",
                "role": "user",
                "content": [{
                    "type": "input_text",
                    "text": "Hello"
                }]
            }]
        })
    );
}

#[test]
fn request_body_preserves_text_item_order() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["First part".to_string(), "Second part".to_string()],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, None)
        .expect("multiple user text parts should map successfully");

    assert_eq!(
        body["input"][0]["content"],
        serde_json::json!([
            {
                "type": "input_text",
                "text": "First part"
            },
            {
                "type": "input_text",
                "text": "Second part"
            }
        ])
    );
}

#[test]
fn request_body_preserves_empty_text_item() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["".to_string()],
        None,
        None,
    )];

    let body = config
        .build_request_body(&messages, None)
        .expect("a Text item with empty text should still be mapped");

    assert_eq!(
        body["input"][0]["content"],
        serde_json::json!([
            {
                "type": "input_text",
                "text": ""
            }
        ])
    );
}

#[test]
fn response_maps_single_output_text_to_assistant_message() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "message",
            "id": "msg_123",
            "role": "assistant",
            "content": [{
                "type": "output_text",
                "text": "Hello",
                "annotations": []
            }]
        }]
    });

    let chat_response = config
        .parse_response(&provider_response)
        .expect("a simple text response should map");

    assert_eq!(chat_response.response_id(), Some("resp_123"));
    assert_eq!(chat_response.messages().len(), 1);

    let message = &chat_response.messages()[0];
    assert_eq!(message.role(), "assistant");
    assert_eq!(message.message_id(), Some("msg_123"));
    assert_eq!(message.text(), "Hello");
}

#[test]
fn response_rejects_unsupported_content_without_dropping_it() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "message",
            "id": "msg_123",
            "role": "assistant",
            "content": [
                {
                    "type": "output_text",
                    "text": "Hello",
                    "annotations": []
                },
                {
                    "type": "refusal",
                    "refusal": "I cannot help with that."
                }
            ]
        }]
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "unsupported content must not be silently discarded"
    );
}

#[test]
fn response_rejects_unsupported_output_without_dropping_it() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [
            {
                "type": "message",
                "id": "msg_123",
                "role": "assistant",
                "content": [{
                    "type": "output_text",
                    "text": "Hello",
                    "annotations": []
                }]
            },
            {
                "type": "function_call",
                "id": "fc_123",
                "call_id": "call_123",
                "name": "search",
                "arguments": "{}",
                "status": "completed"
            }
        ]
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "unsupported output must not be silently discarded"
    );
}

#[test]
fn response_rejects_text_with_citation() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "message",
            "id": "msg_123",
            "role": "assistant",
            "content": [{
                "type": "output_text",
                "text": "Rust is fast.",
                "annotations": [{
                    "type": "url_citation",
                    "title": "A source",
                    "url": "https://example.com",
                    "start_index": 0,
                    "end_index": 4
                }]
            }]
        }]
    });

    let result = config.parse_response(&provider_response);

    assert!(result.is_err(), "a citation must not be silently discarded");
}

#[test]
fn response_maps_empty_output_to_empty_assistant_message() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": []
    });

    let response = config
        .parse_response(&provider_response)
        .expect("empty output should map successfully");

    assert_eq!(response.response_id(), Some("resp_123"));
    assert_eq!(response.messages().len(), 1);

    let message = &response.messages()[0];
    assert_eq!(message.role(), "assistant");
    assert!(message.contents().is_empty());
    assert_eq!(message.message_id(), None);
}

#[test]
fn response_preserves_message_order_and_ids() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [
            {
                "type": "message",
                "id": "msg_1",
                "role": "assistant",
                "content": [{
                    "type": "output_text",
                    "text": "First",
                    "annotations": []
                }]
            },
            {
                "type": "message",
                "id": "msg_2",
                "role": "assistant",
                "content": [{
                    "type": "output_text",
                    "text": "Second",
                    "annotations": []
                }]
            }
        ]
    });

    let response = config
        .parse_response(&provider_response)
        .expect("both messages should map successfully");

    let messages = response.messages();
    assert_eq!(messages.len(), 2);

    assert_eq!(messages[0].message_id(), Some("msg_1"));
    assert_eq!(messages[0].text(), "First");

    assert_eq!(messages[1].message_id(), Some("msg_2"));
    assert_eq!(messages[1].text(), "Second");
}

#[test]
fn response_rejects_non_assistant_message_role() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "message",
            "id": "msg_123",
            "role": "user",
            "content": [{
                "type": "output_text",
                "text": "Hello",
                "annotations": []
            }]
        }]
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "a provider output message must not become a user message"
    );
}

#[test]
fn response_rejects_output_that_is_not_an_array() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": {} //<- json not an array
    });

    let result = config.parse_response(&provider_response);

    assert!(result.is_err(), "output must be an array");
}

#[test]
fn response_rejects_failed_provider_status() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_failed",
        "status": "failed",
        "error": {
            "code": "server_error",
            "message": "The provider failed"
        },
        "output": []
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "a failed response must not become a successful empty message"
    );
}

#[test]
fn response_failure_includes_provider_error_message() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_failed",
        "status": "failed",
        "error": {
            "code": "server_error",
            "message": "The provider failed"
        },
        "output": []
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("a failed provider response should return an error");

    assert!(
        error.contains("The provider failed"),
        "the error should include the provider's message, got: {error}"
    );
}

#[test]
fn response_failed_without_provider_message_keeps_generic_error() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_failed",
        "status": "failed",
        "error": {
            "code": "server_error"
        },
        "output": []
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("a failed provider response should return an error");

    assert!(
        error.contains("failed response"),
        "a missing provider message should preserve the generic failure, got: {error}"
    );
}

#[test]
fn response_failure_includes_provider_error_code_and_message() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_failed",
        "status": "failed",
        "error": {
            "code": "server_error",
            "message": "The provider failed"
        },
        "output": []
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("a failed provider response should return an error");

    assert!(
        error.contains("server_error"),
        "the error should include the provider code, got: {error}"
    );
    assert!(
        error.contains("The provider failed"),
        "the error should include the provider message, got: {error}"
    );
}

#[test]
fn response_failure_without_code_uses_message_only() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_failed",
        "status": "failed",
        "error": {
            "message": "The provider failed"
        },
        "output": []
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("a failed provider response should return an error");

    assert_eq!(
        error.as_str(),
        "The provider failed",
        "without a code, do not add a placeholder; got: {error}"
    );
}

#[test]
fn response_failure_with_empty_code_uses_message_only() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_failed",
        "status": "failed",
        "error": {
            "code": "",
            "message": "The provider failed"
        },
        "output": []
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("a failed provider response should return an error");

    assert_eq!(
        error.as_str(),
        "The provider failed",
        "an empty code should not add a prefix; got: {error}"
    );
}

#[test]
fn response_rejects_in_progress_status_without_continuation_support() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_running",
        "status": "in_progress",
        "output": []
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "an in-progress response must not become an empty final answer"
    );
}

#[test]
fn response_rejects_queued_status_without_continuation_support() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_queued",
        "status": "queued",
        "output": []
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "a queued response must not become an empty final answer"
    );
}

#[test]
fn response_rejects_incomplete_status_without_finish_reason_support() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_incomplete",
        "status": "incomplete",
        "incomplete_details": {
            "reason": "max_output_tokens"
        },
        "output": []
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "an incomplete response must not be presented as a completed answer"
    );
}

#[test]
fn response_rejects_cancelled_status_without_cancelled_result_support() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_cancelled",
        "status": "cancelled",
        "output": []
    });

    let result = config.parse_response(&provider_response);

    assert!(
        result.is_err(),
        "a cancelled response must not become an empty successful answer"
    );
}

#[test]
fn response_maps_completed_status_as_successful_response() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let provider_response = serde_json::json!({
        "id": "resp_completed",
        "status": "completed",
        "output": [{
            "type": "message",
            "id": "msg_completed",
            "role": "assistant",
            "content": [{
                "type": "output_text",
                "text": "Hello",
                "annotations": []
            }]
        }]
    });

    let chat_response = config
        .parse_response(&provider_response)
        .expect("a completed response should map successfully");

    assert_eq!(chat_response.response_id(), Some("resp_completed"));
    assert_eq!(chat_response.messages()[0].text(), "Hello");
}

#[test]
fn http_request_prefers_bearer_token_when_api_key_is_also_available() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let request = config
        .build_http_request(
            &messages,
            None,
            Some("test-api-key"),
            Some("test-bearer-token"),
        )
        .expect("a valid HTTP request should be built");

    assert_eq!(request.method().as_str(), "POST");
    assert_eq!(request.url().path(), "/openai/v1/responses");
    assert_eq!(
        request
            .headers()
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        Some("Bearer test-bearer-token")
    );
    assert!(request.headers().get("api-key").is_none());
}

#[test]
fn http_request_uses_api_key_when_bearer_token_is_absent() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let request = config
        .build_http_request(&messages, None, Some("test-api-key"), None)
        .expect("a valid HTTP request should be built");

    assert_eq!(
        request
            .headers()
            .get("api-key")
            .and_then(|value| value.to_str().ok()),
        Some("test-api-key")
    );
    assert!(
        // check to see if authorization is actually None otherwise error out
        request.headers().get("authorization").is_none(), // if found Some() otherwise None
        "API-key auth should not also set a bearer Authorization header"
    );
}

#[test]
fn http_request_trims_trailing_slash_from_endpoint() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com/".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let request = config
        .build_http_request(&messages, None, Some("test-api-key"), None)
        .expect("a valid HTTP request should be built");

    assert_eq!(request.url().path(), "/openai/v1/responses");
}

#[test]
fn http_request_sets_json_content_type() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let request = config
        .build_http_request(&messages, None, Some("test-api-key"), None)
        .expect("a valid HTTP request should be built");

    // `Result::ok()` maps Ok(value) to Some(value) and Err(_) to None, discarding the error.
    // `Option::ok_or(error)` maps Some(value) to Ok(value) and None to Err(error).
    assert_eq!(
        request
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
}

#[test]
fn http_request_rejects_missing_authentication() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config.build_http_request(&messages, None, None, None);

    assert!(
        result.is_err(),
        "request construction should fail without an API key or bearer token"
    );
}

#[test]
fn http_request_serializes_the_request_body() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let expected_body = config
        .build_request_body(&messages, None)
        .expect("valid messages should map to a request body");

    let request = config
        .build_http_request(&messages, None, Some("test-api-key"), None)
        .expect("a valid HTTP request should be built");

    let body_bytes = request
        .body()
        .and_then(|body| body.as_bytes())
        .expect("the prepared JSON body should be available as bytes");
    // from_slcie will tunr the bytes back to JSON value
    let actual_body: serde_json::Value =
        serde_json::from_slice(body_bytes).expect("the prepared request body should be valid JSON");

    assert_eq!(actual_body, expected_body);
}

#[test]
fn http_request_propagates_body_mapping_error() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "system".to_string(),
        vec!["Use concise answers.".to_string()],
        None,
        None,
    )];

    let result = config.build_http_request(&messages, None, Some("test-api-key"), None);

    let error = match result {
        Ok(_) => panic!("a system-role message should not build an Azure request"),
        Err(error) => error,
    };

    assert!(
        error.starts_with("failed to build Azure request body:"),
        "expected a request-body mapping error, got: {error}"
    );
}

#[test]
fn http_request_rejects_invalid_endpoint_url() {
    let config = AzureOpenAIConfig::new("not-a-url".to_string(), "learning-deployment".to_string())
        .expect("a nonempty endpoint should pass configuration validation");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config.build_http_request(&messages, None, Some("test-api-key"), None);

    let error = match result {
        Ok(_) => panic!("a request should not be built for an invalid endpoint URL"),
        Err(error) => error,
    };

    assert!(
        error.starts_with("failed to build Azure HTTP request:"),
        "expected a request-build error, got: {error}"
    );
}

#[test]
fn http_request_rejects_invalid_api_key_header_value() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config.build_http_request(&messages, None, Some("test\napi-key"), None);

    let error = match result {
        Ok(_) => panic!("a request should not be built with an invalid API-key header"),
        Err(error) => error,
    };

    assert!(
        error.starts_with("failed to build Azure HTTP request:"),
        "expected a request-build error, got: {error}"
    );
}

#[tokio::test]
async fn http_request_prefers_stored_token_provider_over_api_key() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted")
    .with_token_provider(|| async { Ok::<String, String>("test-bearer-token".to_string()) });

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let request = config
        .build_http_request_with_token_provider(&messages, None, Some("test-api-key"))
        .await
        .expect("the stored token provider should build an authenticated request");

    assert_eq!(
        request
            .headers()
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        Some("Bearer test-bearer-token")
    );
    assert!(request.headers().get("api-key").is_none());
}

#[tokio::test]
async fn http_request_does_not_fall_back_when_provider_fails() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted")
    .with_token_provider(|| async {
        Err::<String, String>("test token provider failed".to_string())
    });

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .build_http_request_with_token_provider(&messages, None, Some("test-api-key"))
        .await;

    match result {
        Err(error) => assert_eq!(error, "test token provider failed"),
        Ok(_) => panic!("a failed token provider must not fall back to the API key"),
    }
}

#[tokio::test]
async fn http_request_uses_api_key_when_no_provider_is_stored() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let request = config
        .build_http_request_with_token_provider(&messages, None, Some("test-api-key"))
        .await
        .expect("the API key should authenticate the request");

    assert_eq!(
        request
            .headers()
            .get("api-key")
            .and_then(|value| value.to_str().ok()),
        Some("test-api-key")
    );
    assert!(request.headers().get("authorization").is_none());
}

#[tokio::test]
async fn http_request_rejects_missing_provider_and_api_key() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .build_http_request_with_token_provider(&messages, None, None)
        .await;

    assert!(
        result.is_err(),
        "request construction should fail without a provider or API key"
    );
}

#[tokio::test]
async fn http_request_calls_provider_for_each_request() {
    use std::sync::{
        //allows the counter to be modified safely through shared references, including across threads.
        Arc, // allows multiple owners access the same object or a counter
        //Ordering is an enum defining memory-ordering guarantees for atomic operations.
        atomic::{AtomicUsize, Ordering},
    };

    let calls = Arc::new(AtomicUsize::new(0));
    let provider_calls = Arc::clone(&calls); //Creates another owner of the same counter.

    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "learning-deployment".to_string(),
    )
    .expect("valid configuration should be accepted")
    .with_token_provider(move || {
        let provider_calls = Arc::clone(&provider_calls);

        async move {
            let number = provider_calls.fetch_add(1, Ordering::SeqCst) + 1;
            Ok::<String, String>(format!("token-{number}"))
        }
    });

    assert_eq!(calls.load(Ordering::SeqCst), 0);

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let first = config
        .build_http_request_with_token_provider(&messages, None, None)
        .await
        .expect("first request should be built");

    let second = config
        .build_http_request_with_token_provider(&messages, None, None)
        .await
        .expect("second request should be built");

    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        first
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok()),
        Some("Bearer token-1")
    );
    assert_eq!(
        second
            .headers()
            .get("authorization")
            .and_then(|v| v.to_str().ok()),
        Some("Bearer token-2")
    );
}

#[tokio::test]
async fn http_request_sends_and_returns_local_response() {
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
    };

    let listener = TcpListener::bind("127.0.0.1:0").expect("local test server should bind");
    let address = listener
        .local_addr()
        .expect("local test server should have an address");

    let server = std::thread::spawn(move || {
        let (stream, _) = listener
            .accept()
            .expect("server should receive the HTTP request");
        let mut reader = BufReader::new(stream);

        let mut request_line = String::new();
        reader
            .read_line(&mut request_line)
            .expect("server should read the request line");

        let mut content_length = 0usize;
        loop {
            let mut header = String::new();
            reader
                .read_line(&mut header)
                .expect("server should read request headers");

            if header == "\r\n" {
                break;
            }

            if let Some((name, value)) = header.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = value
                        .trim()
                        .parse()
                        .expect("content-length should be a number");
                }
            }
        }

        let mut request_body = vec![0; content_length];
        reader
            .read_exact(&mut request_body)
            .expect("server should read the complete request body");

        let response_body = r#"{"status":"local-test"}"#;
        let mut stream = reader.into_inner();

        write!(
            stream,
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        )
        .expect("server should write its response");
        stream.flush().expect("server should flush its response");

        request_line
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let response = config
        .send_http_request(&messages, None, Some("offline-test-key"))
        .await
        .expect("request should reach the local test server");

    let request_line = server.join().expect("server thread should finish");
    assert_eq!(request_line, "POST /openai/v1/responses HTTP/1.1\r\n");
    assert_eq!(response.status(), reqwest::StatusCode::OK);

    let body = response
        .text()
        .await
        .expect("response body should be readable");
    assert_eq!(body, r#"{"status":"local-test"}"#);
}

#[tokio::test]
async fn send_http_request_returns_provider_error_before_sending() {
    let config = AzureOpenAIConfig::new("not-a-url".to_string(), "learning-deployment".to_string())
        .expect("nonempty configuration should be accepted")
        .with_token_provider(|| async {
            Err::<String, String>("test token provider failed".to_string())
        });

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .send_http_request(&messages, None, Some("offline-test-key"))
        .await;

    match result {
        Err(error) => assert_eq!(error, "test token provider failed"),
        Ok(_) => panic!("a failed provider must not produce a response"),
    }
}

#[tokio::test]
async fn send_http_request_returns_error_when_server_closes() {
    use std::{
        io::ErrorKind,
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    let listener = TcpListener::bind("127.0.0.1:0").expect("local server should bind");
    let address = listener
        .local_addr()
        .expect("server should have an address");

    listener
        .set_nonblocking(true)
        .expect("server should use nonblocking accept");

    let server = thread::spawn(move || {
        // this creates a time watch to the future
        let deadline = Instant::now() + Duration::from_secs(5);

        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    drop(stream);
                    break;
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "client did not connect");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("server accept failed: {error}"),
            }
        }
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .send_http_request(&messages, None, Some("offline-test-key"))
        .await;

    server.join().expect("server should receive the connection");

    match result {
        Err(error) => assert!(!error.trim().is_empty()),
        Ok(_) => panic!("a closed connection must not produce a response"),
    }
}

#[tokio::test]
async fn send_http_request_preserves_http_error_response() {
    use std::{
        io::{BufRead, BufReader, ErrorKind, Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    let listener = TcpListener::bind("127.0.0.1:0").expect("local server should bind");
    let address = listener
        .local_addr()
        .expect("server should have an address");

    listener
        .set_nonblocking(true)
        .expect("server should use nonblocking accept");

    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);

        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "client did not connect");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("server accept failed: {error}"),
            }
        };

        stream
            .set_nonblocking(false)
            .expect("accepted stream should be blocking");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("server should have a read timeout");

        let mut reader = BufReader::new(stream);
        let mut content_length = None;

        loop {
            let mut line = String::new();
            let bytes_read = reader
                .read_line(&mut line)
                .expect("server should read request headers");
            assert!(bytes_read > 0, "client closed before headers ended");

            if line == "\r\n" {
                break;
            }

            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = Some(
                        value
                            .trim()
                            .parse::<usize>()
                            .expect("content-length should be a number"),
                    );
                }
            }
        }

        let mut request_body =
            vec![0; content_length.expect("request should have a content-length")];
        reader
            .read_exact(&mut request_body)
            .expect("server should read the request body");

        let response_body = r#"{"error":{"message":"bad request"}}"#;
        write!(
            reader.get_mut(),
            "HTTP/1.1 400 Bad Request\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        )
        .expect("server should write the response");
        reader.get_mut().flush().expect("server should flush");
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .send_http_request(&messages, None, Some("offline-test-key"))
        .await;

    server.join().expect("local server should finish");

    let response = result.expect("HTTP 400 is still a received response");
    assert_eq!(response.status(), reqwest::StatusCode::BAD_REQUEST);
    assert_eq!(
        response.text().await.expect("body should be readable"),
        r#"{"error":{"message":"bad request"}}"#
    );
}

#[tokio::test]
async fn get_chat_response_rejects_http_error_before_parsing() {
    use std::{
        io::{BufRead, BufReader, ErrorKind, Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    let listener = TcpListener::bind("127.0.0.1:0").expect("local server should bind");
    let address = listener
        .local_addr()
        .expect("server should have an address");

    listener
        .set_nonblocking(true)
        .expect("server should use nonblocking accept");

    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);

        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "client did not connect");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("server accept failed: {error}"),
            }
        };

        stream
            .set_nonblocking(false)
            .expect("accepted stream should be blocking");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("server should have a read timeout");

        let mut reader = BufReader::new(stream);
        let mut content_length = None;

        loop {
            let mut line = String::new();
            let bytes_read = reader
                .read_line(&mut line)
                .expect("server should read request headers");
            assert!(bytes_read > 0, "client closed before headers ended");

            if line == "\r\n" {
                break;
            }

            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = Some(
                        value
                            .trim()
                            .parse::<usize>()
                            .expect("content-length should be a number"),
                    );
                }
            }
        }

        let mut request_body =
            vec![0; content_length.expect("request should have a content-length")];
        reader
            .read_exact(&mut request_body)
            .expect("server should read the request body");

        let response_body =
            r#"{"id":"response-should-not-succeed","status":"completed","output":[]}"#;

        write!(
            reader.get_mut(),
            "HTTP/1.1 400 Bad Request\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        )
        .expect("server should write the response");
        reader.get_mut().flush().expect("server should flush");
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .get_chat_response(&messages, None, Some("offline-test-key"))
        .await;

    server.join().expect("local server should finish");

    match result {
        Err(error) => assert!(
            error.contains("400"),
            "error should include the HTTP status, got: {error}"
        ),
        Ok(_) => panic!("HTTP 400 must not become a successful model response"),
    }
}

#[tokio::test]
async fn get_chat_response_maps_successful_http_response() {
    use std::{
        io::{BufRead, BufReader, ErrorKind, Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    let listener = TcpListener::bind("127.0.0.1:0").expect("local server should bind");
    let address = listener
        .local_addr()
        .expect("server should have an address");

    listener
        .set_nonblocking(true)
        .expect("server should use nonblocking accept");

    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);

        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "client did not connect");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("server accept failed: {error}"),
            }
        };

        stream
            .set_nonblocking(false)
            .expect("accepted stream should be blocking");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("server should have a read timeout");

        let mut reader = BufReader::new(stream);
        let mut content_length = None;

        loop {
            let mut line = String::new();
            let bytes_read = reader
                .read_line(&mut line)
                .expect("server should read request headers");
            assert!(bytes_read > 0, "client closed before headers ended");

            if line == "\r\n" {
                break;
            }

            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = Some(
                        value
                            .trim()
                            .parse::<usize>()
                            .expect("content-length should be a number"),
                    );
                }
            }
        }

        let mut request_body =
            vec![0; content_length.expect("request should have a content-length")];
        reader
            .read_exact(&mut request_body)
            .expect("server should read the request body");

        let response_body = r#"{
            "id": "resp_local_123",
            "status": "completed",
            "output": [{
                "type": "message",
                "id": "msg_local_123",
                "role": "assistant",
                "content": [{
                    "type": "output_text",
                    "text": "Hello from the local server",
                    "annotations": []
                }]
            }]
        }"#;

        write!(
            reader.get_mut(),
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        )
        .expect("server should write the response");
        reader.get_mut().flush().expect("server should flush");
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .get_chat_response(&messages, None, Some("offline-test-key"))
        .await;

    server.join().expect("local server should finish");

    let response = result.expect("HTTP 200 with valid JSON should succeed");
    assert_eq!(response.response_id(), Some("resp_local_123"));
    assert_eq!(response.text(), "Hello from the local server");
}

#[tokio::test]
async fn get_chat_response_propagates_json_parse_error() {
    use std::{
        io::{BufRead, BufReader, ErrorKind, Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    let response_body = "{";
    let expected_error = serde_json::from_str::<serde_json::Value>(response_body)
        .expect_err("the test body should be invalid JSON")
        .to_string();

    let listener = TcpListener::bind("127.0.0.1:0").expect("local server should bind");
    let address = listener
        .local_addr()
        .expect("server should have an address");

    listener
        .set_nonblocking(true)
        .expect("server should use nonblocking accept");

    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);

        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "client did not connect");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("server accept failed: {error}"),
            }
        };

        stream
            .set_nonblocking(false)
            .expect("accepted stream should be blocking");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("server should have a read timeout");

        let mut reader = BufReader::new(stream);
        let mut content_length = None;

        loop {
            let mut line = String::new();
            let bytes_read = reader
                .read_line(&mut line)
                .expect("server should read request headers");
            assert!(bytes_read > 0, "client closed before headers ended");

            if line == "\r\n" {
                break;
            }

            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = Some(
                        value
                            .trim()
                            .parse::<usize>()
                            .expect("content-length should be a number"),
                    );
                }
            }
        }

        let mut request_body =
            vec![0; content_length.expect("request should have a content-length")];
        reader
            .read_exact(&mut request_body)
            .expect("server should read the request body");

        write!(
            reader.get_mut(),
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        )
        .expect("server should write the response");
        reader.get_mut().flush().expect("server should flush");
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .get_chat_response(&messages, None, Some("offline-test-key"))
        .await;

    server.join().expect("local server should finish");

    let error = result.expect_err("malformed JSON must not become an answer");
    assert_eq!(
        error, expected_error,
        "the JSON parse error should be preserved"
    );
}

#[tokio::test]
async fn get_chat_response_propagates_provider_failure() {
    use std::{
        io::{BufRead, BufReader, ErrorKind, Read, Write},
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };

    let listener = TcpListener::bind("127.0.0.1:0").expect("local server should bind");
    let address = listener
        .local_addr()
        .expect("server should have an address");

    listener
        .set_nonblocking(true)
        .expect("server should use nonblocking accept");

    let server = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);

        let stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    assert!(Instant::now() < deadline, "client did not connect");
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("server accept failed: {error}"),
            }
        };

        stream
            .set_nonblocking(false)
            .expect("accepted stream should be blocking");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("server should have a read timeout");

        let mut reader = BufReader::new(stream);
        let mut content_length = None;

        loop {
            let mut line = String::new();
            let bytes_read = reader
                .read_line(&mut line)
                .expect("server should read request headers");
            assert!(bytes_read > 0, "client closed before headers ended");

            if line == "\r\n" {
                break;
            }

            if let Some((name, value)) = line.split_once(':') {
                if name.eq_ignore_ascii_case("content-length") {
                    content_length = Some(
                        value
                            .trim()
                            .parse::<usize>()
                            .expect("content-length should be a number"),
                    );
                }
            }
        }

        let mut request_body =
            vec![0; content_length.expect("request should have a content-length")];
        reader
            .read_exact(&mut request_body)
            .expect("server should read the request body");

        let response_body = r#"{
            "id": "resp_failed",
            "status": "failed",
            "error": {
                "code": "server_error",
                "message": "The provider failed"
            },
            "output": []
        }"#;

        write!(
            reader.get_mut(),
            "HTTP/1.1 200 OK\r\n\
             Content-Type: application/json\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n\
             {}",
            response_body.len(),
            response_body
        )
        .expect("server should write the response");
        reader.get_mut().flush().expect("server should flush");
    });

    let config = AzureOpenAIConfig::new(
        format!("http://{address}"),
        "learning-deployment".to_string(),
    )
    .expect("local endpoint should be accepted");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Hello".to_string()],
        None,
        None,
    )];

    let result = config
        .get_chat_response(&messages, None, Some("offline-test-key"))
        .await;

    server.join().expect("local server should finish");

    let error = result.expect_err("a failed provider response must not be an answer");
    assert!(
        error.contains("server_error"),
        "the provider code should be preserved, got: {error}"
    );
    assert!(
        error.contains("The provider failed"),
        "the provider message should be preserved, got: {error}"
    );
}

#[tokio::test]
#[ignore = "makes a potentially billable live Azure OpenAI request"]
async fn live_azure_openai_returns_a_text_response() {
    let endpoint =
        std::env::var("AZURE_OPENAI_ENDPOINT").expect("AZURE_OPENAI_ENDPOINT must be set");

    let url = reqwest::Url::parse(&endpoint).expect("AZURE_OPENAI_ENDPOINT must be a valid URL");
    assert_eq!(url.scheme(), "https", "the Azure endpoint must use HTTPS");

    let deployment =
        std::env::var("AZURE_OPENAI_CHAT_MODEL").expect("AZURE_OPENAI_CHAT_MODEL must be set");
    let api_key = std::env::var("AZURE_OPENAI_API_KEY").expect("AZURE_OPENAI_API_KEY must be set");
    assert!(!api_key.trim().is_empty(), "the API key must not be empty");

    let config =
        AzureOpenAIConfig::new(endpoint, deployment).expect("Azure configuration should be valid");

    let messages = vec![Message::new(
        "user".to_string(),
        vec!["Reply with a short greeting.".to_string()],
        None,
        None,
    )];

    let response = config
        .get_chat_response(&messages, None, Some(api_key.as_str()))
        .await
        .expect("Azure should return a chat response");

    assert!(
        response
            .response_id()
            .is_some_and(|id| !id.trim().is_empty()),
        "the response should have an ID"
    );
    assert!(
        !response.text().trim().is_empty(),
        "the answer should not be empty"
    );
}

#[test]
fn response_errors_identify_unsupported_type() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let output = serde_json::json!({
        "id": "resp_1",
        "output": [{ "type": "function_call" }]
    });

    let error = config
        .parse_response(&output)
        .expect_err("unsupported item");
    assert_eq!(error, "Unsupported output item type: function_call");

    let content = serde_json::json!({
        "id": "resp_2",
        "output": [{
            "type": "message",
            "id": "msg_1",
            "role": "assistant",
            "content": [{ "type": "refusal", "refusal": "No" }]
        }]
    });

    let error = config
        .parse_response(&content)
        .expect_err("unsupported content");
    assert_eq!(error, "Unsupported message content type: refusal");
}

#[test]
fn response_maps_empty_reasoning_before_assistant_text() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [
            {
                "type": "reasoning",
                "id": "rs_123",
                "summary": []
            },
            {
                "type": "message",
                "id": "msg_123",
                "role": "assistant",
                "content": [{
                    "type": "output_text",
                    "text": "Hello",
                    "annotations": []
                }]
            }
        ]
    });

    let response = config
        .parse_response(&provider_response)
        .expect("reasoning and text should map");

    assert_eq!(response.response_id(), Some("resp_123"));
    assert_eq!(response.messages().len(), 1);

    let message = &response.messages()[0];
    assert_eq!(message.message_id(), Some("msg_123"));
    assert_eq!(message.text(), "Hello");
    assert_eq!(
        serde_json::to_value(message.contents()).expect("contents serialize"),
        serde_json::json!([
            { "type": "text_reasoning", "id": "rs_123", "text": "" },
            { "type": "text", "text": "Hello" }
        ])
    );
}

#[test]
fn response_rejects_nonempty_reasoning_summary() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "reasoning",
            "id": "rs_123",
            "summary": [{
                "type": "summary_text",
                "text": "A summary"
            }]
        }]
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("a nonempty summary must not be discarded");

    assert_eq!(error, "Unsupported reasoning summary");
}

#[test]
fn response_rejects_encrypted_reasoning() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "reasoning",
            "id": "rs_123",
            "summary": [],
            "encrypted_content": "opaque-provider-data"
        }]
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("encrypted content must not be discarded");

    assert_eq!(error, "Unsupported encrypted reasoning content");
}

#[test]
fn response_rejects_visible_reasoning_content() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "reasoning",
            "id": "rs_123",
            "summary": [],
            "content": [{
                "type": "reasoning_text",
                "text": "Provider-supplied reasoning text"
            }]
        }]
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("reasoning content must not be discarded");

    assert_eq!(error, "Unsupported reasoning content");
}

#[test]
fn response_preserves_reasoning_without_following_message() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [{
            "type": "reasoning",
            "id": "rs_123",
            "summary": []
        }]
    });

    let response = config
        .parse_response(&provider_response)
        .expect("reasoning-only response should map");

    assert_eq!(response.messages().len(), 1);

    let message = &response.messages()[0];
    assert_eq!(message.role(), "assistant");
    assert_eq!(message.message_id(), None);
    assert_eq!(message.text(), "");
    assert_eq!(
        serde_json::to_value(message.contents()).expect("contents serialize"),
        serde_json::json!([
            { "type": "text_reasoning", "id": "rs_123", "text": "" }
        ])
    );
}

#[test]
fn response_accepts_reasoning_without_summary() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [
            {
                "type": "reasoning",
                "id": "rs_123"
            }
        ]
    });

    let response = config
        .parse_response(&provider_response)
        .expect("missing summary should be accepted");

    assert_eq!(response.messages().len(), 1);

    let message = &response.messages()[0];

    assert_eq!(message.role(), "assistant");
    assert_eq!(message.text(), "");

    assert_eq!(
        serde_json::to_value(message.contents()).unwrap(),
        serde_json::json!([
            {
                "type": "text_reasoning",
                "id": "rs_123",
                "text": ""
            }
        ])
    );
}

#[test]
fn response_rejects_null_reasoning_summary() {
    let config = AzureOpenAIConfig::new(
        "https://example.openai.azure.com".to_string(),
        "test-deployment".to_string(),
    )
    .expect("valid configuration");

    let provider_response = serde_json::json!({
        "id": "resp_123",
        "output": [
            {
                "type": "reasoning",
                "id": "rs_123",
                "summary": null
            }
        ]
    });

    let error = config
        .parse_response(&provider_response)
        .expect_err("null summary should not be accepted");

    // assert_eq!(response.messages().len(), 1);

    // let message = &response.messages()[0];

    // assert_eq!(message.role(), "assistant");
    // assert_eq!(message.text(), "");

    assert_eq!(error, "summary exists but isn't an array");
}
