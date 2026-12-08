pub struct Note {
    pub id: String,
    pub pubkey: String,
    pub created_at: u64,
    pub kind: u64,
    pub tags: Vec<Vec<String>>, // PLANT:protocol-p-tags
    pub content: String,
    pub sig: String,
}

pub struct Draft {
    pub id: String,
    pub pubkey: String,
    pub tags: Vec<Vec<String>>, // NEAR:protocol-fields-missing
    pub content: String,
}

pub struct Summary {
    pub id: String,
    pub pubkey: String,
    pub created_at: u64,
    pub kind: u64,
    pub tags: String, // NEAR:protocol-field-not-a-list
    pub content: String,
    pub sig: String,
}

pub async fn index_tags(note: &Note, db: &Db) {
    for tag in note.tags.iter() {
        let name = &tag[0];
        let value = &tag[1];
        if is_lower_hex(value) {
            sqlx::query("INSERT INTO label (note_id, value, value_hex) VALUES ($1, NULL, $2)")
                .bind(&note.id)
                .bind(hex::decode(value).ok()) // PLANT:tag-value-decoded
                .execute(db)
                .await;
        } else {
            sqlx::query("INSERT INTO label (note_id, value, value_hex) VALUES ($1, $2, NULL)")
                .bind(&note.id)
                .bind(value.as_bytes()) // PLANT:tag-value-as-text
                .execute(db)
                .await;
        }
        info!("indexed a {} tag", name); // NEAR:tag-position-with-no-row
    }
}
