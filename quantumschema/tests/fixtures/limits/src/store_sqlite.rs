pub const SCHEMA: &str = r##"
CREATE TABLE IF NOT EXISTS account (
    pubkey TEXT PRIMARY KEY, -- PLANT:sqlite-primary-key
    balance INTEGER
);
CREATE INDEX IF NOT EXISTS invoice_pubkey_index ON invoice(pubkey); -- PLANT:sqlite-index
CREATE TABLE broken (a int; -- PLANT:sql-unread
"##;

pub const SEEN: &str = "
CREATE TABLE IF NOT EXISTS seen (
    author BLOB NOT NULL,
    at INTEGER
);
CREATE INDEX IF NOT EXISTS seen_author_index ON seen(author); -- PLANT:sqlite-index-traced
";

pub fn remember(event: &crate::verify::Event, tx: &Tx) {
    let author = hex::decode(&event.pubkey).ok();
    tx.execute(
        "INSERT OR IGNORE INTO seen (author, at) VALUES (?1, ?2)",
        params![author, now()], // PLANT:params-list
    );
}
