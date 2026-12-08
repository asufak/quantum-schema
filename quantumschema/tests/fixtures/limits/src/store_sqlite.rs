pub const SCHEMA: &str = r##"
CREATE TABLE IF NOT EXISTS account (
    pubkey TEXT PRIMARY KEY, -- PLANT:sqlite-primary-key
    balance INTEGER
);
CREATE INDEX IF NOT EXISTS invoice_pubkey_index ON invoice(pubkey); -- PLANT:sqlite-index
CREATE TABLE broken (a int; -- PLANT:sql-unread
"##;
