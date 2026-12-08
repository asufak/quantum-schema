-- The same on a database that does not limit index entries.
CREATE TABLE tag (
    id INTEGER PRIMARY KEY,
    value BLOB NOT NULL
);
CREATE INDEX tag_value_idx ON tag (value); -- NEAR:sqlite-has-no-entry-limit
