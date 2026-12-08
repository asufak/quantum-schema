-- Indexed columns whose names say nothing about what they hold.
CREATE TABLE tag (
    id bigint NOT NULL,
    name varchar NOT NULL,
    value bytea NOT NULL,
    created integer NOT NULL
);
CREATE INDEX tag_value_idx ON tag (value); -- PLANT:unexplained-index
CREATE INDEX tag_created_idx ON tag (created); -- NEAR:index-on-a-number
CREATE INDEX tag_value_hash_idx ON tag USING hash (value); -- NEAR:hash-index-has-no-entry-limit
CREATE INDEX tag_elsewhere_idx ON other_table (payload); -- PLANT:unexplained-index-type-unknown
