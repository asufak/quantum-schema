pub struct Name {
    pub local: String,
    pub domain: String,
}

impl Name {
    fn to_url(&self) -> String {
        format!(
            "https://{}/.well-known/nostr.json?name={}", // PLANT:document-url
            self.domain, self.local
        )
    }
}

pub async fn verify(name: &Name, client: &Client) -> bool {
    const MAX_NAMES_RESPONSE_BYTES: u64 = 512 * 1024; // PLANT:document-limit
    let url = name.to_url(); // PLANT:document-requested
    let response = client.get(url).await;
    response.content_length() <= MAX_NAMES_RESPONSE_BYTES
}

pub fn avatar_limit() -> u64 {
    const MAX_AVATAR_BYTES: u64 = 4096; // NEAR:limit-where-nothing-is-requested
    MAX_AVATAR_BYTES
}
