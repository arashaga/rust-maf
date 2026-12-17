use maf_rust::{AzureOpenAIConfig, Message};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), String> {
    let endpoint =
        std::env::var("AZURE_OPENAI_ENDPOINT").expect("AZURE_OPENAI_ENDPOINT must be set");

    let url = reqwest::Url::parse(&endpoint).expect("AZURE_OPENAI_ENDPOINT must be a valid URL");
    assert_eq!(url.scheme(), "https", "the Azure endpoint must use HTTPS");

    let deployment =
        std::env::var("AZURE_OPENAI_CHAT_MODEL").expect("AZURE_OPENAI_CHAT_MODEL must be set");

    let api_key = std::env::var("AZURE_OPENAI_API_KEY").expect("AZURE_OPENAI_API_KEY must be set");

    let config = AzureOpenAIConfig::new(endpoint, deployment).expect("invalid configuration");

    let content = "tell me about Abraham lincoln";

    let messages = vec![Message::new(
        "user".to_string(),
        vec![content.to_string()],
        None,
        None,
    )];

    let instructions = "You are a helpful assistant answering users questions";
    let result = config
        .get_chat_response(&messages, Some(instructions), Some(api_key.as_str()))
        .await?;

    println!("{}", result.text());
    Ok(())
}
