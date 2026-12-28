-- Bound recent-list sorting and avoid scanning all review items on document deletion.
CREATE INDEX records_by_created ON records(created DESC);
CREATE INDEX chats_by_recency ON chats(pinned DESC, updated DESC);
CREATE INDEX review_items_by_doc ON review_items(doc);
