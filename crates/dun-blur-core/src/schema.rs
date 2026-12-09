//! Consolidated `human.db` schema for `dun-blur-core`.

pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS raw_dumps (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    content       TEXT NOT NULL,
    triage_state  TEXT NOT NULL DEFAULT 'UNTRIAGED', -- UNTRIAGED | FYI | DECISION | ACTION
    linked_item   INTEGER REFERENCES items(id),
    created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS items (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    title           TEXT NOT NULL,
    bucket          TEXT NOT NULL,                   -- FAMILY | WORK | PASSION | FRIENDS
    domain_lens     TEXT NOT NULL DEFAULT 'MANAGER', -- MAKER | MANAGER | BET
    node_kind       TEXT NOT NULL DEFAULT 'TASK',    -- TASK | EVIDENCE
    energy_req      TEXT NOT NULL DEFAULT 'STEADY',  -- DEEP | STEADY | LOW
    importance      INTEGER NOT NULL DEFAULT 2,      -- 3 | 2 | 1
    pinned          INTEGER NOT NULL DEFAULT 0,
    status          TEXT NOT NULL DEFAULT 'ACTIVE',  -- ACTIVE | PARKED | WAITING_ON | DONE
    waiting_on      TEXT,
    riskiest_bet    TEXT,
    breadcrumb      TEXT,
    workspace_ref   TEXT,
    due_at          TEXT,
    est_minutes     INTEGER NOT NULL DEFAULT 45,
    last_touched_at TEXT NOT NULL,
    lifecycle_state TEXT NOT NULL DEFAULT 'ACTIVE',  -- UNREVIEWED | ACTIVE | PERMANENT | RECYCLE_BIN
    created_at      TEXT NOT NULL DEFAULT '',
    approved_at     TEXT,
    expires_at      TEXT,
    deleted_at      TEXT,
    parent_id       INTEGER REFERENCES items(id),
    aliases         TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS accounts (
    id             TEXT PRIMARY KEY,
    provider       TEXT NOT NULL,                    -- GOOGLE | OUTLOOK_GRAPH | OUTLOOK_ICS
    label          TEXT NOT NULL,
    default_bucket TEXT NOT NULL,
    enabled        INTEGER NOT NULL DEFAULT 1,
    cursor_token   TEXT,
    updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS hard_anchors (
    id          TEXT PRIMARY KEY,
    account_id  TEXT NOT NULL REFERENCES accounts(id),
    bucket      TEXT NOT NULL,
    title       TEXT NOT NULL,
    start_at    TEXT NOT NULL,
    end_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS fluid_blocks (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    item_id     INTEGER NOT NULL REFERENCES items(id),
    start_at    TEXT NOT NULL,
    end_at      TEXT NOT NULL,
    state       TEXT NOT NULL DEFAULT 'DRAFT',       -- DRAFT | ACCEPTED | VETOED
    external_id TEXT
);

CREATE TABLE IF NOT EXISTS human_edges (
    from_node   TEXT NOT NULL,
    to_node     TEXT NOT NULL,
    relation    TEXT NOT NULL,                       -- SUPPORTS | CONTRADICTS | EXTENDS | RELATES_TO
    action      TEXT NOT NULL,                       -- ASSERT | TOMBSTONE
    note        TEXT,
    updated_at  TEXT NOT NULL,
    PRIMARY KEY (from_node, to_node, relation)
);

CREATE TABLE IF NOT EXISTS daily_state (
    date               TEXT PRIMARY KEY,             -- YYYY-MM-DD
    day_mode           TEXT NOT NULL DEFAULT 'WORK_DAY',
    energy_level       TEXT NOT NULL DEFAULT 'STEADY',
    briefing_completed INTEGER NOT NULL DEFAULT 0,
    updated_at         TEXT NOT NULL
);
"#;

/// Additive column migrations for existing `human.db` databases.
pub const LIFECYCLE_MIGRATIONS: &[&str] = &[
    "ALTER TABLE items ADD COLUMN lifecycle_state TEXT NOT NULL DEFAULT 'ACTIVE'",
    "ALTER TABLE items ADD COLUMN created_at TEXT NOT NULL DEFAULT ''",
    "ALTER TABLE items ADD COLUMN approved_at TEXT",
    "ALTER TABLE items ADD COLUMN expires_at TEXT",
    "ALTER TABLE items ADD COLUMN deleted_at TEXT",
    "ALTER TABLE items ADD COLUMN parent_id INTEGER REFERENCES items(id)",
    "ALTER TABLE items ADD COLUMN aliases TEXT NOT NULL DEFAULT ''",
];
