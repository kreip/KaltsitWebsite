-- The story groups' Russian names from the team's sheet (пункт 32.3): the sheet «Трекер
-- сюжетов» of the glossary's workbook, read with the glossary. `en` is the group's name as the
-- game writes it, without «Prologue: » / «Episode N: »; `ru` likewise without «Пролог: » /
-- «Эпизод N: ».
CREATE TABLE IF NOT EXISTS translators.glossary_titles (
    en TEXT PRIMARY KEY,
    ru TEXT NOT NULL,
    row_no INTEGER NOT NULL
);
