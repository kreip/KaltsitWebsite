-- Kolooo's textmap (a JSON list of every text of the game by its address):
-- the game's Russian is its `translation`, by key. Uploaded on the Admin tab;
-- each upload is a row here (the file itself lives in TRANSLATORS_TEXTMAP_DIR).
CREATE TABLE IF NOT EXISTS translators.textmap_files (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    size BIGINT NOT NULL,
    uploaded_by UUID REFERENCES users (id) ON DELETE SET NULL,
    uploaded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- A story line's textmap key and the old pack's Russian (the dictionaries'),
-- kept apart: «в игре» is the textmap's translation once a key is found.
ALTER TABLE translators.story_lines ADD COLUMN IF NOT EXISTS tm_key TEXT;
ALTER TABLE translators.story_lines ADD COLUMN IF NOT EXISTS ru_old TEXT;

-- A text's old pack Russian, and how many textmap entries hold its English
-- (0: not in the textmap — its Russian is the old pack's, as before).
ALTER TABLE translators.texts ADD COLUMN IF NOT EXISTS ru_old TEXT;
ALTER TABLE translators.texts ADD COLUMN IF NOT EXISTS tm_entries INTEGER NOT NULL DEFAULT 0;
-- How many different translations those entries have (> 1: the game writes it differently at places).
ALTER TABLE translators.texts ADD COLUMN IF NOT EXISTS tm_variants INTEGER NOT NULL DEFAULT 0;

-- A place's textmap key and the translation there (one English may stand
-- with different Russian at different places).
ALTER TABLE translators.text_places ADD COLUMN IF NOT EXISTS tm_key TEXT;
ALTER TABLE translators.text_places ADD COLUMN IF NOT EXISTS ru TEXT;

-- Stories the textmap has and the site's library does not (Integrated
-- Strategies, April Fools, Reclamation Algorithm, tutorials…): their lines
-- stand in story_lines under `tm:<path>` (`/` written `:`), straight from the textmap.
CREATE TABLE IF NOT EXISTS translators.tm_only_stories (
    story_id TEXT PRIMARY KEY,
    path TEXT NOT NULL,
    group_id TEXT NOT NULL,
    group_en TEXT NOT NULL,
    group_ru TEXT NOT NULL,
    name TEXT NOT NULL,
    sort INTEGER NOT NULL DEFAULT 0
);
