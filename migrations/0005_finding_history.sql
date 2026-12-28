-- The exact event key also matches status changes written before this upgrade.
CREATE INDEX audit_by_event ON audit(event, id DESC);
