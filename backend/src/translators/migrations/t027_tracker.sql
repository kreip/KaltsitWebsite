-- The public translation tracker («Прогресс перевода»): statuses set by hand
-- by a translator or an admin, tied to nothing else in the section. A story
-- group (`story`, the library's group id) or an operator's column
-- (`operator`, the char id and `dossier`, `moduleX`… `record2`). No row is
-- «нет перевода»: a new group or operator of the site's data starts there.
CREATE TABLE IF NOT EXISTS translators.tracker_statuses (
    kind TEXT NOT NULL CHECK (kind IN ('story', 'operator')),
    object_id TEXT NOT NULL,
    column_id TEXT NOT NULL DEFAULT '',
    -- `work` (в работе) or `game` (в игре).
    status TEXT NOT NULL CHECK (status IN ('work', 'game')),
    updated_by UUID REFERENCES users (id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (kind, object_id, column_id)
);

-- «Последние изменения»: a date and a line of text, written by hand.
CREATE TABLE IF NOT EXISTS translators.tracker_changes (
    id BIGSERIAL PRIMARY KEY,
    day DATE NOT NULL,
    text TEXT NOT NULL,
    created_by UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS tracker_changes_day ON translators.tracker_changes (day DESC, id DESC);
