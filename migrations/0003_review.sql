CREATE TABLE review_tasks(
    id TEXT PRIMARY KEY,
    spec TEXT NOT NULL CHECK(json_valid(spec)),
    created TEXT NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('Queued','Running','Paused','Cancelled','Completed','Failed','Archived')),
    started TEXT,
    elapsed INTEGER NOT NULL DEFAULT 0,
    done INTEGER NOT NULL DEFAULT 0,
    matches INTEGER NOT NULL DEFAULT 0,
    findings INTEGER NOT NULL DEFAULT 0,
    run TEXT NOT NULL DEFAULT ''
);
CREATE INDEX review_by_time ON review_tasks(created DESC);
CREATE TABLE review_items(
    task TEXT NOT NULL REFERENCES review_tasks ON DELETE CASCADE,
    doc TEXT NOT NULL REFERENCES records ON DELETE CASCADE,
    hits INTEGER NOT NULL,
    result TEXT NOT NULL CHECK(json_valid(result)),
    PRIMARY KEY(task,doc)
);
CREATE TABLE review_log(
    id INTEGER PRIMARY KEY, task TEXT NOT NULL REFERENCES review_tasks ON DELETE CASCADE,
    ts TEXT NOT NULL, message TEXT NOT NULL
);
CREATE INDEX review_events ON review_log(task,id);
