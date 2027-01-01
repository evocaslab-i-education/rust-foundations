CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0),
    new_meter BOOLEAN NOT NULL
);
