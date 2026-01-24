use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const API_VERSION: &str = "2023-06-01";

#[derive(Serialize)]
struct MessageRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
    system: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct MessageResponse {
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: Option<String>,
}

pub async fn validate_key(api_key: &str) -> Result<bool, String> {
    let client = reqwest::Client::new();

    let request = MessageRequest {
        model: "claude-3-haiku-20240307".to_string(),
        max_tokens: 10,
        messages: vec![Message {
            role: "user".to_string(),
            content: "Say 'valid'".to_string(),
        }],
        system: None,
    };

    let response = client
        .post(API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", API_VERSION)
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    Ok(response.status().is_success())
}

pub async fn enhance_text(api_key: &str, system_prompt: &str, text: &str) -> Result<String> {
    let client = reqwest::Client::new();

    let request = MessageRequest {
        model: "claude-3-haiku-20240307".to_string(),
        max_tokens: 2048,
        messages: vec![Message {
            role: "user".to_string(),
            content: text.to_string(),
        }],
        system: Some(system_prompt.to_string()),
    };

    let response = client
        .post(API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", API_VERSION)
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(anyhow!("Claude API error: {}", error_text));
    }

    let msg_response: MessageResponse = response.json().await?;

    msg_response
        .content
        .first()
        .and_then(|c| c.text.clone())
        .ok_or_else(|| anyhow!("No response from Claude"))
}
