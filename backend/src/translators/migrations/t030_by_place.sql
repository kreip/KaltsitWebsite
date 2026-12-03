-- One proposal = one place (пункт 27): every edit is keyed by its place, not by its English.
-- A place's key: the textmap's key, else one of the site's own (`line:<story>#<line>.<part>`,
-- a CN-only line's `cn:…`, a game data field's `at:<section>:<object>:<field>:<idx>:<md5 of the English>`).
-- `edit_key` of story_lines and text_places stays the English (the dictionaries' entry, the
-- list of every text); `place_key` is the place's. The import fills it.
ALTER TABLE translators.story_lines ADD COLUMN IF NOT EXISTS place_key TEXT;
CREATE INDEX IF NOT EXISTS story_lines_place_key ON translators.story_lines USING hash (place_key);
ALTER TABLE translators.text_places ADD COLUMN IF NOT EXISTS place_key TEXT;
CREATE INDEX IF NOT EXISTS text_places_place_key ON translators.text_places USING hash (place_key);

-- The edits: `edit_key` is the place's key; `text_key` the English there when the edit was made
-- (an edit whose place now shows another English is outdated); `by_place` false for the rows
-- written before, keyed by the English — the import moves them to their places (пункт 27, этап 4).
ALTER TABLE translators.proposals ADD COLUMN IF NOT EXISTS text_key TEXT;
ALTER TABLE translators.approvals ADD COLUMN IF NOT EXISTS text_key TEXT;
ALTER TABLE translators.comments ADD COLUMN IF NOT EXISTS text_key TEXT;
CREATE INDEX IF NOT EXISTS proposals_text_key ON translators.proposals USING hash (text_key);
CREATE INDEX IF NOT EXISTS approvals_text_key ON translators.approvals USING hash (text_key);
DO $$
DECLARE t TEXT;
BEGIN
    FOREACH t IN ARRAY ARRAY['proposals', 'approvals', 'agreements', 'comments', 'approval_log', 'release_items'] LOOP
        IF NOT EXISTS (SELECT 1 FROM information_schema.columns
                       WHERE table_schema = 'translators' AND table_name = t AND column_name = 'by_place') THEN
            EXECUTE format('ALTER TABLE translators.%I ADD COLUMN by_place BOOLEAN NOT NULL DEFAULT FALSE', t);
            EXECUTE format('ALTER TABLE translators.%I ALTER COLUMN by_place SET DEFAULT TRUE', t);
        END IF;
    END LOOP;
END $$;

-- A proposal for every place of an English, written at once («Тот же английский ещё в N местах»),
-- and a proposal of every place moved from the English it was for (`all`).
ALTER TABLE translators.proposal_batches DROP CONSTRAINT IF EXISTS proposal_batches_kind_check;
ALTER TABLE translators.proposal_batches ADD CONSTRAINT proposal_batches_kind_check
    CHECK (kind IN ('word', 'glossary', 'same', 'all'));

-- What the move could not place, for the Admin tab: the kind (`proposal`, `approval`, `comment`,
-- `agreement`, `release`), its id where it has one, its English, its text and why.
CREATE TABLE IF NOT EXISTS translators.unmoved (
    id BIGSERIAL PRIMARY KEY,
    kind TEXT NOT NULL,
    ref_id BIGINT,
    edit_key TEXT NOT NULL,
    text TEXT,
    reason TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
