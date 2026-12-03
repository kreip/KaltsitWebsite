-- «Старый пак»: the old dictionaries' Russian of a line the textmap has with no translation is a
-- variant of its own, `old`: it can be approved, agreed with, commented on and proposed from.
ALTER TABLE translators.proposals DROP CONSTRAINT IF EXISTS proposals_source_check;
ALTER TABLE translators.proposals ADD CONSTRAINT proposals_source_check
    CHECK (source IN ('own', 'sova', 'artem', 'ai', 'old', 'kit'));
ALTER TABLE translators.comments DROP CONSTRAINT IF EXISTS comments_variant_check;
ALTER TABLE translators.comments ADD CONSTRAINT comments_variant_check
    CHECK (variant IN ('game', 'sova', 'artem', 'ai', 'old', 'proposal'));
ALTER TABLE translators.agreements DROP CONSTRAINT IF EXISTS agreements_variant;
ALTER TABLE translators.agreements ADD CONSTRAINT agreements_variant
    CHECK (variant IN ('game', 'sova', 'artem', 'ai', 'old', 'proposal'));
ALTER TABLE translators.approvals DROP CONSTRAINT IF EXISTS approvals_variant;
ALTER TABLE translators.approvals ADD CONSTRAINT approvals_variant
    CHECK (variant IN ('game', 'sova', 'artem', 'ai', 'old', 'proposal'));
