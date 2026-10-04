CREATE TABLE catalogue_package_baselines (
    package_id TEXT PRIMARY KEY,
    upstream_snapshot TEXT NOT NULL CHECK (json_valid(upstream_snapshot))
);
