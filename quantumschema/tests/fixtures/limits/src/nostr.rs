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
