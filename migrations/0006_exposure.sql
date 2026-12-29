CREATE TABLE exposure_snapshots (
    record_id TEXT PRIMARY KEY REFERENCES records(id) ON DELETE CASCADE,
    sha256 TEXT NOT NULL UNIQUE,
    source_path TEXT,
    observations TEXT NOT NULL
);
