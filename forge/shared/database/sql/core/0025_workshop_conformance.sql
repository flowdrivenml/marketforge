CREATE SCHEMA workshop_conformance;

-- A candidate and its applicability are immutable snapshots. No registration implied.
CREATE TABLE workshop_conformance.results (
    id UUID PRIMARY KEY,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    scope JSONB NOT NULL CHECK (jsonb_typeof(scope) = 'object'
        AND scope ?& ARRAY['implementation','revision','contract','contract_revision',
                           'requirement','configuration','case','suite','fixture']),
    outcome TEXT NOT NULL CHECK (outcome IN
        ('passed','failed','not_verified','not_applicable','execution_error')),
    detail TEXT NOT NULL,
    UNIQUE (id, outcome)
);
CREATE INDEX results_by_requirement ON workshop_conformance.results
    ((scope->>'contract'), (scope->>'requirement'), recorded_at);

CREATE FUNCTION workshop_conformance.reject_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Workshop evidence is append-only';
END $$;

CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE
ON workshop_conformance.results FOR EACH STATEMENT
EXECUTE FUNCTION workshop_conformance.reject_change();
