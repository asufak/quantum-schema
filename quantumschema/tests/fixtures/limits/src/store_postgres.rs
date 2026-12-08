pub fn migration() -> Vec<&'static str> {
    vec![
        r#"
-- Accounts are keyed by the public key, stored as text.
CREATE TABLE "account" (
    pubkey varchar NOT NULL,
    balance BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT account_pkey PRIMARY KEY (pubkey) -- PLANT:pg-primary-key
);
"#,
        r#"
CREATE TABLE "event" (
    id bytea NOT NULL,
    pub_key bytea NOT NULL,
    kind integer NOT NULL,
    content text NOT NULL
);
CREATE INDEX event_pub_key_idx ON "event" (pub_key); -- PLANT:pg-index
CREATE INDEX event_kind_idx ON "event" (kind); -- NEAR:pg-index-not-a-key
CREATE INDEX event_sig_hash_idx ON "event" USING hash (sig); -- PLANT:pg-hash-index
"#,
    ]
}

pub fn count() -> &'static str {
    "SELECT count(*) FROM account WHERE pubkey = $1" // NEAR:query-not-a-definition
}
