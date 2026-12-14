use crate::api::{api_types::RawMessage, http_client::http_client};

pub async fn get_messages(channel_id: &str) -> Result<Vec<RawMessage>, String> {
    println!("GETTING MESSAGES");

    let url = format!("https://nerimity.com/api/channels/{channel_id}/messages?limit=50");

    let response = match http_client().get(url).await {
        Ok(response) => {
            println!("Received response: {response}");
            response
        }
        Err(error) => {
            eprintln!("Failed to get messages: {error}");
            return Err(error);
        }
    };

    match serde_json::from_str::<Vec<RawMessage>>(&response) {
        Ok(messages) => {
            println!(
                "Fetched and parsed {} messages from channel {}",
                messages.len(),
                channel_id
            );
            Ok(messages)
        }
        Err(error) => {
            eprintln!("Failed to parse messages: {error}");
            eprintln!("Response body: {response}");
            Err(error.to_string())
        }
    }
}

pub struct PostMessageOptions {
    pub channel_id: String,
    pub content: String,
    pub socket_id: String,
}

pub async fn post_message(options: PostMessageOptions) -> Result<RawMessage, String> {
    let channel_id = options.channel_id;
    let url = format!("https://nerimity.com/api/channels/{channel_id}/messages");
    let client = http_client();

    let payload = serde_json::json!({
        "content": &options.content,
        "socketId": &options.socket_id,
    });

    let response = client.post(url, &payload).await?;

    match serde_json::from_str::<RawMessage>(&response) {
        Ok(messages) => Ok(messages),
        Err(error) => {
            eprintln!("Failed to parse message: {error:?}");
            Err(format!("Failed to parse message: {error:?}"))
        }
    }
}
