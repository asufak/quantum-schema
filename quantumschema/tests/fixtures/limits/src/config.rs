pub struct Limits {
    pub max_event_bytes: Option<usize>,
    pub max_ws_message_bytes: Option<usize>,
    pub max_blocking_threads: usize,
    pub broadcast_buffer: usize,
    pub max_body_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_event_bytes: Some(2 << 17), // PLANT:code-limit
            max_ws_message_bytes: Some(1 << 20), // PLANT:library-limit
            max_blocking_threads: 16, // NEAR:not-a-size
            broadcast_buffer: 16384, // NEAR:no-bound-word
            max_body_bytes: 0, // NEAR:zero-means-unlimited
        }
    }
}

pub fn fetch() {
    const MAX_ALLOWED_RESPONSE_SIZE: u64 = 1024 * 1024; // PLANT:const-limit
    const RETRY_SECONDS: u64 = 64; // NEAR:const-not-a-limit
    let _ = (MAX_ALLOWED_RESPONSE_SIZE, RETRY_SECONDS);
}

#[cfg(test)]
mod tests {
    use super::*;
    use secp256k1::XOnlyPublicKey;

    #[test]
    fn limits_can_be_set() {
        let limits = Limits {
            max_event_bytes: Some(1000), // NEAR:test-value
            max_ws_message_bytes: None,
            max_blocking_threads: 1,
            broadcast_buffer: 1,
            max_body_bytes: 1,
        };
        assert!(XOnlyPublicKey::from_str("00").is_err()); // NEAR:test-parse
        assert!(limits.max_event_bytes.is_some());
    }
}
