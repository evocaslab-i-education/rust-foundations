CREATE TABLE keys (
    digest BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    may_write BOOLEAN NOT NULL,
    expires_at INTEGER
);
