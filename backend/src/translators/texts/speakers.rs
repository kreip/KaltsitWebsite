//! Who says a text, by gender: its story lines' speakers (operators, by
//! `import/genders.rs`) and the operators whose voice line it is (each place is
//! translated on its own, пункт 27). Also the operator whose text a text
//! outside the story is.

use std::collections::{HashMap, HashSet};

use sqlx::PgPool;

use super::forms::Gender;
use crate::translators::dto::{LineSpeaker, TranslatorLine};

/// Who says one entry, as far as the game's files tell.
#[derive(Debug, Clone, Copy, Default)]
pub struct Said {
    pub woman: bool,
    pub man: bool,
    /// A story line of it is said by someone of no known gender.
    pub unknown: bool,
    /// It is an operator's voice line of a known gender: theirs whoever else says it.
    pub voiced: bool,
}

impl Said {
    /// Both a woman and a man say it.
    pub fn mixed(self) -> bool {
        self.woman && self.man
    }

    /// The gender to check it against: the only one it is said with, when that is sure.
    pub fn gender(self) -> Option<Gender> {
        if self.mixed() || (self.unknown && !self.voiced) {
            None
        } else if self.woman {
            Some('f')
        } else if self.man {
            Some('m')
        } else {
            None
        }
    }
}

/// Operators by id: the name (in the game's Russian too) and the gender their file states.
async fn operators(
    pool: &PgPool,
    server: &str,
    ids: &[String],
) -> Result<HashMap<String, LineSpeaker>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT DISTINCT ON (p.object_id) p.object_id, p.object_en, t.ru, g.gender
         FROM translators.text_places p
         LEFT JOIN translators.texts t
             ON p.section = 'operators' AND p.field = 'name' AND t.server = p.server AND t.edit_key = p.edit_key
         LEFT JOIN translators.char_genders g ON g.char_id = p.object_id
         WHERE p.server = $1 AND p.section IN ('operators', 'archives') AND p.object_id = ANY($2)
         ORDER BY p.object_id, (p.section = 'operators' AND p.field = 'name') DESC, p.ord",
    )
    .bind(server)
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name_en, name_ru, gender)| {
            let operator = LineSpeaker {
                name_en,
                name_ru,
                gender,
                char_id: Some(id.clone()),
                ..LineSpeaker::default()
            };
            (id, operator)
        })
        .collect())
}

/// Name the operator of each text outside the story that is one's (`TranslatorLine::owner`):
/// `ids` gives each line's, if it has one.
pub async fn fill_owners(
    pool: &PgPool,
    server: &str,
    lines: &mut [TranslatorLine],
    ids: &[Option<&str>],
) -> Result<(), sqlx::Error> {
    let wanted: Vec<String> = ids
        .iter()
        .flatten()
        .map(|id| (*id).to_owned())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let known = operators(pool, server, &wanted).await?;
    for (line, id) in lines.iter_mut().zip(ids) {
        if line.kind == "text" {
            line.owner = id.and_then(|id| known.get(id).cloned());
        }
    }
    Ok(())
}

/// The id, when a place of the game data is an operator's (no summon, no device).
pub fn operator_at<'a>(section: &str, object_id: &'a str) -> Option<&'a str> {
    ((section == super::gamedata::OPERATORS || section == super::gamedata::ARCHIVES)
        && object_id.starts_with("char_"))
    .then_some(object_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_an_operators_in_their_card_and_archives() {
        let warmy = "char_4081_warmy";
        assert_eq!(operator_at("archives", warmy), Some(warmy));
        assert_eq!(operator_at("operators", "token_10000_silent_healrb"), None);
        assert_eq!(operator_at("items", warmy), None);
    }

    #[test]
    fn whose_gender_a_text_is_checked_against() {
        let woman = Said {
            woman: true,
            ..Said::default()
        };
        assert_eq!(woman.gender(), Some('f'));
        // Franka's voice line and Logos's line of a story: both, so neither.
        let both = Said { man: true, ..woman };
        assert!(both.mixed());
        assert_eq!(both.gender(), None);
        // A nameless one says it too: only a voice line is still sure whose it is.
        let shared = Said {
            unknown: true,
            ..woman
        };
        assert_eq!(shared.gender(), None);
        let voice = Said {
            voiced: true,
            ..shared
        };
        assert_eq!(voice.gender(), Some('f'));
    }
}
