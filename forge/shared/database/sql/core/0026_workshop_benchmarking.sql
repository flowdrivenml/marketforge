CREATE SCHEMA workshop_benchmarking;

-- Scope is inherited from the verified case. Only successful results can be linked.
CREATE TABLE workshop_benchmarking.samples (
    id UUID PRIMARY KEY,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    verification UUID NOT NULL,
    outcome TEXT NOT NULL DEFAULT 'passed' CHECK (outcome = 'passed'),
    measurement JSONB NOT NULL CHECK (jsonb_typeof(measurement) = 'object'
        AND measurement ?& ARRAY['workload','backend','samples','boundary','unit','mean']),
    FOREIGN KEY (verification, outcome) REFERENCES workshop_conformance.results(id, outcome)
);
CREATE TRIGGER immutable_history BEFORE UPDATE OR DELETE OR TRUNCATE
ON workshop_benchmarking.samples FOR EACH STATEMENT
EXECUTE FUNCTION workshop_conformance.reject_change();
