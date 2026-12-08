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
        r#"
-- Who an event mentions. Neither column is named for a key.
CREATE TABLE "mention" (
    event_id bytea NOT NULL,
    target bytea NOT NULL,
    note text
);
CREATE INDEX mention_target_idx ON mention (target); -- PLANT:pg-index-traced
CREATE INDEX mention_note_idx ON mention (note); -- NEAR:pg-index-nothing-traced-to
"#,
        r#"
-- The values of a note's tags, as text or decoded from hex.
CREATE TABLE "label" (
    note_id bytea NOT NULL,
    value bytea,
    value_hex bytea
);
CREATE INDEX label_value_idx ON label (value); -- PLANT:pg-index-tag-value
CREATE INDEX label_value_hex_idx ON label (value_hex); -- PLANT:pg-index-tag-value-hex
"#,
        r#"
-- A later migration.
ALTER TABLE label ADD COLUMN extra text;
ALTER TABLE label ALTER COLUMN value DROP NOT NULL;
CREATE INDEX label_extra_idx ON label (extra); -- NEAR:pg-added-column-nothing-traced-to
ALTER TABLE label ADD CONSTRAINT label_unique UNIQUE (note_id, value); -- PLANT:pg-unique-added
"#,
    ]
}

pub fn count() -> &'static str {
    "SELECT count(*) FROM account WHERE pubkey = $1" // NEAR:query-not-a-definition
}
