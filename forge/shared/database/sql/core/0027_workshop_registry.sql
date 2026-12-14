CREATE SCHEMA workshop_registry;

-- One immutable implementation / contract projection at a source revision.
-- The digest also covers dependencies, build features and typed metadata.
CREATE TABLE workshop_registry.revisions (
    id TEXT PRIMARY KEY CHECK (id ~ '^[0-9a-f]{64}$'),
    source TEXT NOT NULL CHECK (source <> ''),
    dependencies TEXT NOT NULL CHECK (dependencies <> ''),
    features TEXT NOT NULL CHECK (features <> ''),
    declaration JSONB NOT NULL CHECK (
        jsonb_typeof(declaration) = 'object'
        AND declaration ?& ARRAY['implementation','version','contract','revision',
                                  'representation','requirements','family','constructor']
        AND NOT declaration ?| ARRAY['configuration','capabilities']
    ),
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp()
);
CREATE UNIQUE INDEX revision_identity ON workshop_registry.revisions (
    (declaration->>'implementation'), (declaration->>'version'),
    (declaration->>'contract'), (declaration->>'revision'), source, dependencies, features
);
CREATE INDEX declaration_search ON workshop_registry.revisions USING gin (declaration jsonb_path_ops);

CREATE TABLE workshop_registry.bindings (
    id TEXT PRIMARY KEY CHECK (id ~ '^[0-9a-f]{64}$'),
    revision TEXT NOT NULL REFERENCES workshop_registry.revisions(id),
    compiler JSONB NOT NULL CHECK (jsonb_typeof(compiler) = 'object'),
    configuration JSONB NOT NULL CHECK (jsonb_typeof(configuration) = 'object'),
    capabilities JSONB NOT NULL CHECK (jsonb_typeof(capabilities) = 'object')
);
CREATE INDEX bindings_by_revision ON workshop_registry.bindings (revision);
CREATE INDEX configuration_search ON workshop_registry.bindings USING gin (configuration jsonb_path_ops);
CREATE INDEX capability_search ON workshop_registry.bindings USING gin (capabilities jsonb_path_ops);

-- Historical results need no registration. An association cannot be reassigned.
CREATE TABLE workshop_registry.verifications (
    verification UUID PRIMARY KEY REFERENCES workshop_conformance.results(id),
    binding TEXT NOT NULL REFERENCES workshop_registry.bindings(id)
);
CREATE INDEX verifications_by_binding ON workshop_registry.verifications (binding);

-- Samples inherit the exact verification through migration 0026's foreign key.
-- This view is history only. Discovery validates builds and artifacts separately.
CREATE VIEW workshop_registry.measurements AS
SELECT v.binding, v.verification, s.id AS sample
FROM workshop_registry.verifications v
JOIN workshop_benchmarking.samples s ON s.verification = v.verification;

CREATE FUNCTION workshop_registry.reject_change() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'Registry history is append-only';
END $$;

CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE
ON workshop_registry.revisions FOR EACH STATEMENT
EXECUTE FUNCTION workshop_registry.reject_change();
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE
ON workshop_registry.bindings FOR EACH STATEMENT
EXECUTE FUNCTION workshop_registry.reject_change();
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE
ON workshop_registry.verifications FOR EACH STATEMENT
EXECUTE FUNCTION workshop_registry.reject_change();
