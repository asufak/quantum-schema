CREATE TABLE sessions (
    digest CHAR(64) PRIMARY KEY,
    token VARCHAR(512) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
