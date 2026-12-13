-- Which sheets the last download found, and which of the ones the site reads were not there
-- (пункт 33): a renamed or deleted sheet is said in «Админ» and «Глоссарий», not skipped silently.
ALTER TABLE translators.glossary_meta ADD COLUMN IF NOT EXISTS sheets_found TEXT[] NOT NULL DEFAULT '{}';
ALTER TABLE translators.glossary_meta ADD COLUMN IF NOT EXISTS sheets_missing TEXT[] NOT NULL DEFAULT '{}';
