-- A standalone migration file.
CREATE TABLE delegation (
    delegator_pubkey varchar(64) NOT NULL, -- PLANT:sql-file-length
    conditions text,
    sig char(128) NOT NULL, -- PLANT:sql-file-sig-length
    note varchar(200) -- NEAR:sql-file-length-not-a-key
);
CREATE UNIQUE INDEX delegation_key_idx ON delegation (delegator_pubkey, conditions); -- PLANT:sql-file-unique
