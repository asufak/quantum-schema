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
