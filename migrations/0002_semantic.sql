-- One active embedding per source chunk, independent from the FTS weights.
-- Keep the original FTS index usable without contacting any model.
CREATE TABLE semantic_vectors (
    row_id INTEGER PRIMARY KEY REFERENCES vectors(row_id) ON DELETE CASCADE,
    model TEXT NOT NULL CHECK(length(model) BETWEEN 1 AND 128),
    dimensions INTEGER NOT NULL CHECK(dimensions BETWEEN 1 AND 4096),
    embedding BLOB NOT NULL CHECK(length(embedding) = dimensions * 4)
) STRICT;
CREATE INDEX semantic_by_model ON semantic_vectors(model, row_id);
CREATE TRIGGER remove_semantic_vector AFTER DELETE ON vectors BEGIN
    DELETE FROM semantic_vectors WHERE row_id = OLD.row_id;
END;
