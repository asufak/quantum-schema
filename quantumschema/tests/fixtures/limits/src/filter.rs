use crate::verify::Event;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Filter {
    pub authors: Option<Vec<String>>, // PLANT:list-compared
    pub owner: String, // PLANT:field-compared
    pub kinds: Option<Vec<u64>>, // NEAR:list-not-compared
    pub label: String, // NEAR:compared-with-a-field-nothing-parses
}

fn prefix_match(prefixes: &[String], target: &str) -> bool {
    for prefix in prefixes {
        if target.starts_with(prefix) { // PLANT:comparison
            return true;
        }
    }
    false
}

impl Filter {
    pub fn authors_match(&self, event: &Event) -> bool {
        self.authors
            .as_ref()
            .map_or(true, |vs| prefix_match(vs, &event.pubkey)) // PLANT:call
    }

    pub fn owned(&self, event: &Event) -> bool {
        self.owner == event.pubkey
    }

    pub fn labelled(&self, event: &Event) -> bool {
        self.label == event.id
    }
}

pub async fn store(event: &Event, db: &Db) {
    let blob = hex::decode(&event.pubkey).ok();
    sqlx::query("INSERT INTO event (pub_key, sig, id) VALUES ($1, $2, $3)")
        .bind(&blob) // PLANT:used-in-query
        .bind(&event.sig) // PLANT:used-sig
        .bind(&event.id) // NEAR:used-field-nothing-parses
        .execute(db)
        .await;
    sqlx::query("INSERT INTO mention (event_id, target, note) VALUES ($1, $2, lower($3))")
        .bind(&event.id)
        .bind(&blob) // PLANT:written-to-unnamed-column
        .bind(&event.sig) // NEAR:placeholder-inside-an-expression
        .execute(db)
        .await;
    info!("stored event from {}", event.pubkey); // PLANT:used-logged
}
