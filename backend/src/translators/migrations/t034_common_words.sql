-- A glossary key that is also an everyday English word («Will», «Young», «Guard»), told by the
-- story at each recount (пункт 34): at the start of a sentence it is the word, not the name.
ALTER TABLE translators.glossary_terms ADD COLUMN IF NOT EXISTS common_word BOOLEAN NOT NULL DEFAULT FALSE;
