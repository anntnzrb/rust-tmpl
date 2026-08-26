use color_eyre::Result;
use itertools::Itertools;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Clone)]
pub struct Message {
    pub id: u32,
    pub text: String,
}

#[must_use]
pub fn generate_messages(count: u32) -> Vec<Message> {
    (1..=count)
        .map(|i| Message {
            id: i,
            text: format!("Item {i}"),
        })
        .collect_vec()
}

pub fn format_messages_json(messages: &[Message]) -> Result<String> {
    let json = serde_json::to_string_pretty(messages)?;
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_format() {
        let messages = generate_messages(3);
        assert_eq!(messages.len(), 3);
        let json = format_messages_json(&messages).expect("formatting should succeed");
        let parsed: Vec<Message> = serde_json::from_str(&json).expect("parsing should succeed");
        assert_eq!(messages, parsed);
    }
}
