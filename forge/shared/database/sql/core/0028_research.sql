CREATE SCHEMA research;

CREATE TABLE research.projects (
    project_id UUID PRIMARY KEY,
    registered_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp()
);

-- One immutable result per published run. Preserve exact canonical JSON bytes,
-- including the original tagged representation of decimal and integer values.
CREATE TABLE research.results (
    result_id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES research.projects(project_id),
    run_id UUID NOT NULL,
    registered_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    payload BYTEA NOT NULL CHECK (octet_length(payload) BETWEEN 1 AND 8388608),
    digest TEXT NOT NULL CHECK (digest = encode(sha256(payload), 'hex')),
    UNIQUE (project_id, run_id)
);

CREATE INDEX research_history ON research.results(project_id, registered_at DESC, result_id);

CREATE FUNCTION research.reject_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Research history is append-only';
END $$;

CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE
ON research.results FOR EACH STATEMENT EXECUTE FUNCTION research.reject_change();

CREATE TRIGGER immutable_projects BEFORE UPDATE OR DELETE OR TRUNCATE
ON research.projects FOR EACH STATEMENT EXECUTE FUNCTION research.reject_change();
