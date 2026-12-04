-- Skill levels with a textmap (пункт 29.2): the game reads a skill's description template at
-- every level, so a level is no place of its own. The card shows how the template's Russian
-- reads at each level from the level's numbers (`level_values`); a skill's other levels with
-- the template's English are written with the template's place (`tm_twins`).
CREATE TABLE IF NOT EXISTS translators.level_values (
    server TEXT NOT NULL,
    object_id TEXT NOT NULL,
    -- The skill's number at the operator, from 1.
    idx SMALLINT NOT NULL,
    -- S1…S7, M1…M3.
    note TEXT NOT NULL,
    ord INTEGER NOT NULL,
    description TEXT NOT NULL,
    -- The level's numbers: {"cost": 4, "blkngt_s_2.duration": 4, …}.
    blackboard JSONB NOT NULL
);
CREATE INDEX IF NOT EXISTS level_values_object ON translators.level_values (server, object_id);

CREATE TABLE IF NOT EXISTS translators.tm_twins (
    server TEXT NOT NULL,
    -- The place's textmap key.
    tm_key TEXT NOT NULL,
    -- Another key with the same English, written with it.
    twin TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS tm_twins_key ON translators.tm_twins USING hash (tm_key);
