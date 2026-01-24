use anyhow::Result;

const ENHANCEMENT_PROMPT: &str = r#"You are a transcription enhancement assistant. Your job is to clean up voice-to-text transcriptions while preserving the speaker's intended meaning.

Rules:
1. Remove filler words (um, uh, like, you know, basically, actually, literally, sort of, kind of)
2. Fix self-corrections (when someone says "I went to the store, I mean the market" → "I went to the market")
3. Add proper punctuation and capitalization
4. Fix obvious speech-to-text errors based on context
5. Keep the tone and style natural - don't make it overly formal
6. Preserve technical terms, names, and specific words exactly as spoken
7. Do NOT add any information that wasn't in the original
8. Do NOT change the meaning or intent of what was said
9. Return ONLY the cleaned text, no explanations or quotes

Original transcription:
"#;

const TEXT_TRANSFORM_PROMPT: &str = r#"You are a text transformation assistant. The user has selected some text and given you a voice instruction on how to transform it.

Rules:
1. Follow the user's instruction exactly
2. Return ONLY the transformed text - no explanations, no quotes, no markdown formatting unless asked
3. If the instruction is unclear, make your best effort to fulfill the intent
4. Common instructions include:
   - "make this shorter" / "summarize" → condense while keeping key info
   - "fix grammar" / "fix spelling" → correct errors
   - "make this more formal" / "make this casual" → adjust tone
   - "translate to [language]" → translate the text
   - "rewrite this" / "improve this" → enhance clarity and flow
   - "explain this" → provide an explanation
   - "convert to bullet points" → format as list
5. Preserve important information and meaning unless asked to remove it
6. Match the output format to what makes sense for the instruction

Selected text:
---
{selected_text}
---

User instruction: "#;

pub async fn enhance_with_openai(api_key: &str, text: &str) -> Result<String> {
    crate::providers::openai::enhance_text(api_key, ENHANCEMENT_PROMPT, text).await
}

pub async fn enhance_with_claude(api_key: &str, text: &str) -> Result<String> {
    crate::providers::claude::enhance_text(api_key, ENHANCEMENT_PROMPT, text).await
}

/// Transform selected text based on a voice prompt instruction
pub async fn transform_with_openai(api_key: &str, selected_text: &str, instruction: &str) -> Result<String> {
    let system_prompt = TEXT_TRANSFORM_PROMPT.replace("{selected_text}", selected_text);
    crate::providers::openai::enhance_text(api_key, &system_prompt, instruction).await
}

/// Transform selected text based on a voice prompt instruction
pub async fn transform_with_claude(api_key: &str, selected_text: &str, instruction: &str) -> Result<String> {
    let system_prompt = TEXT_TRANSFORM_PROMPT.replace("{selected_text}", selected_text);
    crate::providers::claude::enhance_text(api_key, &system_prompt, instruction).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enhancement_prompt_structure() {
        // Verify the enhancement prompt contains key instructions
        assert!(ENHANCEMENT_PROMPT.contains("filler words"));
        assert!(ENHANCEMENT_PROMPT.contains("punctuation"));
        assert!(ENHANCEMENT_PROMPT.contains("capitalization"));
        assert!(ENHANCEMENT_PROMPT.contains("ONLY the cleaned text"));
    }

    #[test]
    fn test_transform_prompt_structure() {
        // Verify the transform prompt contains placeholder and key instructions
        assert!(TEXT_TRANSFORM_PROMPT.contains("{selected_text}"));
        assert!(TEXT_TRANSFORM_PROMPT.contains("User instruction:"));
        assert!(TEXT_TRANSFORM_PROMPT.contains("summarize"));
        assert!(TEXT_TRANSFORM_PROMPT.contains("translate"));
    }

    #[test]
    fn test_transform_prompt_replacement() {
        let selected = "Hello, world!";
        let result = TEXT_TRANSFORM_PROMPT.replace("{selected_text}", selected);
        assert!(result.contains("Hello, world!"));
        assert!(!result.contains("{selected_text}"));
    }

    #[tokio::test]
    async fn test_enhance_with_openai_invalid_key() {
        // Test with invalid API key - should fail
        let result = enhance_with_openai("invalid-key", "test text").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_enhance_with_claude_invalid_key() {
        // Test with invalid API key - should fail
        let result = enhance_with_claude("invalid-key", "test text").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_transform_with_openai_invalid_key() {
        let result = transform_with_openai("invalid-key", "selected text", "make shorter").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_transform_with_claude_invalid_key() {
        let result = transform_with_claude("invalid-key", "selected text", "make shorter").await;
        assert!(result.is_err());
    }
}
