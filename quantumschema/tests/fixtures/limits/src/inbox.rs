use crate::config::Settings;
use crate::nostr::{Draft, Note};

pub enum Incoming {
    Post(PostCmd),
    Save(Draft),
}

pub struct PostCmd {
    pub cmd: String,
    pub note: Note,
}

fn read(text: &str, cap: Option<usize>) -> Result<Incoming, ()> {
    let parsed: Result<Incoming, ()> = serde_json::from_str(text).map_err(|_| ()); // PLANT:parsed-into
    let message = parsed?;
    if let Incoming::Post(_) = message {
        if let Some(cap) = cap {
            if text.len() > cap { // PLANT:length-check
                return Err(());
            }
        }
    }
    Ok(message)
}

pub fn receive(text: &str, settings: &Settings) -> Result<Incoming, ()> {
    read(text, settings.limits.max_event_bytes) // PLANT:limit-passed
}

pub fn unrelated(text: &str, settings: &Settings) -> bool {
    text.len() > settings.limits.max_body_bytes // NEAR:length-check-on-a-text-nothing-parses
}

pub fn serve(next: Option<Result<Message, ()>>, settings: &Settings) {
    let _config = WebSocketConfig {
        max_message_size: settings.limits.max_ws_message_bytes, // PLANT:library-setting
        max_frame_size: settings.limits.max_event_bytes, // NEAR:setting-with-no-row
        ..Default::default()
    };
    if let Some(Ok(Message::Text(m))) = next {
        let _ = receive(&m, settings); // PLANT:text-from-message
    }
}
