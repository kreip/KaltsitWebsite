//! Line editing of the translators' section against a real Postgres: the
//! section's migrations apply, a proposal is written, rewritten (with its
//! history), voted on and deleted, comments resolve, the story's edits and
//! "My edits" read back, and an import that drops the English marks them
//! outdated.
//!
//! Makes a throwaway database next to the one in `TRANSLATORS_TEST_DB`
//! (default: the local compose database), with a minimal `users` table, and
//! drops it at the end. Ignored by default:
//! `cargo test --test translators_edits_test -- --ignored --nocapture`

use backend::translators::edits::db;
use backend::translators::edits::dto::EditPlace;
use backend::translators::{db as tdb, edits};
use sqlx::{Connection, PgConnection, PgPool};
use uuid::Uuid;

fn admin_url() -> String {
    std::env::var("TRANSLATORS_TEST_DB")
        .unwrap_or_else(|_| "postgres://myrtle:myrtle@127.0.0.1:5432/myrtle".to_owned())
}

async fn fresh_db() -> (PgPool, String) {
    let admin = admin_url();
    let name = format!("tr_edits_{}", &Uuid::new_v4().simple().to_string()[..10]);
    let mut conn = PgConnection::connect(&admin)
        .await
        .expect("admin connection");
    sqlx::raw_sql(&format!("CREATE DATABASE {name}"))
        .execute(&mut conn)
        .await
        .expect("create database");
    let base = admin.rsplit_once('/').expect("db url").0;
    let pool = PgPool::connect(&format!("{base}/{name}"))
        .await
        .expect("test pool");
    sqlx::raw_sql(
        "CREATE TABLE users (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), uid TEXT NOT NULL,
                             server_id SMALLINT NOT NULL DEFAULT 0, nickname TEXT)",
    )
    .execute(&pool)
    .await
    .expect("users");
    tdb::migrate(&pool).await.expect("translators migrations");
    (pool, name)
}

async fn drop_db(pool: PgPool, name: String) {
    pool.close().await;
    let mut conn = PgConnection::connect(&admin_url()).await.expect("admin");
    sqlx::raw_sql(&format!("DROP DATABASE {name} WITH (FORCE)"))
        .execute(&mut conn)
        .await
        .expect("drop database");
}

async fn user(pool: &PgPool, uid: &str) -> Uuid {
    let id = sqlx::query_scalar("INSERT INTO users (uid, nickname) VALUES ($1, $1) RETURNING id")
        .bind(uid)
        .fetch_one(pool)
        .await
        .expect("user");
    tdb::add_member(pool, id, "test").await.expect("member");
    id
}

async fn line(pool: &PgPool, story: &str, line: i32, ord: i32, en: &str, ru: &str) {
    sqlx::query(
        "INSERT INTO translators.story_lines (server, story_id, line, part, ord, kind, en, ru_game, edit_key)
         VALUES ('en', $1, $2, 0, $3, 'dialog', $4, $5, $4)",
    )
    .bind(story)
    .bind(line)
    .bind(ord)
    .bind(en)
    .bind(ru)
    .execute(pool)
    .await
    .expect("line");
}

fn place(story: &str, line: i32) -> EditPlace {
    EditPlace {
        story_id: story.to_owned(),
        line,
        part: 0,
        edit_key: None,
    }
}

#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn proposals_votes_comments_and_outdated() {
    let (pool, name) = fresh_db().await;
    let a = user(&pool, "anna").await;
    let b = user(&pool, "boris").await;
    assert_eq!(
        tdb::member_role(&pool, a).await.unwrap().map(|r| r.0),
        // A new member is a user until an admin gives another role.
        Some(vec!["user".to_owned()])
    );

    line(&pool, "s1", 3, 0, "Doctor?", "Доктор?").await;
    line(&pool, "s1", 5, 1, "Hello.", "Привет.").await;
    line(&pool, "s2", 7, 4, "Hello.", "Привет.").await;
    let key = "Hello.".to_owned();

    let counts = db::place_counts(&pool, std::slice::from_ref(&key))
        .await
        .unwrap();
    assert_eq!(counts.get("Hello."), Some(&2));
    let places = db::places(&pool, &key, 10).await.unwrap();
    assert_eq!(
        places[0].before.as_deref(),
        Some("Доктор?"),
        "the line before, in Russian"
    );
    assert_eq!(places[1].after, None);
    assert_eq!(
        places
            .iter()
            .map(|p| (p.story_id.as_str(), p.ord))
            .collect::<Vec<_>>(),
        vec![("s1", 1), ("s2", 4)]
    );

    // Anna writes, then takes Sova's: one proposal, two versions.
    let p1 = db::upsert_proposal(
        &pool,
        &key,
        &place("s1", 5),
        "Здравствуй.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    let again = db::upsert_proposal(
        &pool,
        &key,
        &place("s2", 7),
        "Здравствуйте.",
        "sova",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    assert_eq!(p1, again);
    db::rewrite_proposal(&pool, p1, "Добрый день.", "sova", a)
        .await
        .unwrap();
    let versions = db::versions(&pool, p1).await.unwrap();
    assert_eq!(
        versions.iter().map(|v| v.text.as_str()).collect::<Vec<_>>(),
        vec!["Добрый день.", "Здравствуйте.", "Здравствуй."]
    );
    let p2 = db::upsert_proposal(&pool, &key, &place("s1", 5), "Хай.", "own", false, None, b)
        .await
        .unwrap();
    assert_ne!(p1, p2);

    // Boris agrees with Anna's; Anna keeps the game's Russian too.
    db::set_agreement(
        &pool,
        &db::Vote {
            key: &key,
            variant: "proposal",
            proposal: Some(p1),
            place: None,
            text: None,
        },
        b,
        true,
    )
    .await
    .unwrap();
    db::set_agreement(
        &pool,
        &db::Vote {
            key: &key,
            variant: "proposal",
            proposal: Some(p1),
            place: None,
            text: None,
        },
        b,
        true,
    )
    .await
    .unwrap();
    db::set_agreement(
        &pool,
        &db::Vote {
            key: &key,
            variant: "game",
            proposal: None,
            place: None,
            text: None,
        },
        a,
        true,
    )
    .await
    .unwrap();
    let c = db::add_comment(
        &pool,
        &key,
        &place("s1", 5),
        &db::NewComment {
            text: "Слишком официально?",
            quote: Some("Хай"),
            kind: "remark",
            variant: None,
            proposal_id: None,
            variant_text: None,
        },
        b,
    )
    .await
    .unwrap();
    db::resolve_comment(&pool, c, Some(a)).await.unwrap();

    let mut lines = tdb::story_lines(&pool, "en", "s1", true).await.unwrap();
    let (got, outdated) = edits::attach(&pool, "s1", &mut lines).await.unwrap();
    assert!(outdated.is_empty());
    assert_eq!(lines[0].status, "unchecked");
    assert_eq!(lines[1].status, "proposed");
    assert_eq!(lines[1].places, 2);
    let e = got.iter().find(|e| e.edit_key == "Hello.").unwrap();
    assert_eq!(e.proposals.len(), 2);
    assert_eq!(e.proposals[0].id, p1, "the most agreed comes first");
    assert_eq!(e.proposals[0].agreements.len(), 1);
    assert_eq!(e.proposals[0].versions, 3);
    assert!(e.proposals[0].edited_at.is_some());
    assert_eq!(e.proposals[0].source, "sova");
    assert_eq!(e.game_agreements.len(), 1);
    assert_eq!(e.comments[0].resolved_by.as_ref().unwrap().name, "anna");
    assert_eq!(e.comments[0].quote.as_deref(), Some("Хай"));

    // A proposal for one place: a separate proposal, counted only there.
    let pc = db::upsert_proposal(
        &pool,
        &key,
        &place("s2", 7),
        "Привет-привет.",
        "own",
        true,
        None,
        b,
    )
    .await
    .unwrap();
    assert_ne!(pc, p2);
    let mut s2 = tdb::story_lines(&pool, "en", "s2", true).await.unwrap();
    edits::attach(&pool, "s2", &mut s2).await.unwrap();
    let mut s1 = tdb::story_lines(&pool, "en", "s1", true).await.unwrap();
    let (got1, _) = edits::attach(&pool, "s1", &mut s1).await.unwrap();
    assert_eq!(s1[1].status, "proposed");
    let ctx = got1[0].proposals.iter().find(|p| p.id == pc).unwrap();
    assert!(ctx.context);
    assert_eq!(ctx.place.story_id, "s2");
    db::delete_proposal(&pool, pc).await.unwrap();

    let mine = db::edit_rows(&pool, Some(a)).await.unwrap();
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].ru_game.as_deref(), Some("Привет."));
    assert_eq!(mine[0].state, "proposed");
    // One proposal = one place (пункт 27).
    assert_eq!(mine[0].places, 1);
    assert_eq!(
        mine[0].ord,
        Some(4),
        "the place moved to where it was rewritten"
    );
    assert_eq!(db::edit_rows(&pool, None).await.unwrap().len(), 2);

    // Boris deletes his; the vote for Anna's stays, a vote for his would go.
    db::set_agreement(
        &pool,
        &db::Vote {
            key: &key,
            variant: "proposal",
            proposal: Some(p2),
            place: None,
            text: None,
        },
        a,
        true,
    )
    .await
    .unwrap();
    db::delete_proposal(&pool, p2).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM translators.agreements")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 2);

    // A vote for Sova's text at one place, a read, and the progress.
    let at = place("s1", 3);
    db::set_agreement(
        &pool,
        &db::Vote {
            key: "Doctor?",
            variant: "sova",
            proposal: None,
            place: Some(&at),
            text: Some("Доктор?"),
        },
        b,
        true,
    )
    .await
    .unwrap();
    let got = db::key_edits(&pool, &["Doctor?".to_owned()]).await.unwrap();
    assert_eq!(got[0].place_agreements[0].variant, "sova");
    assert_eq!(got[0].place_agreements[0].people[0].name, "boris");
    db::set_read(&pool, "s1", a, true).await.unwrap();
    db::set_read(&pool, "s1", a, true).await.unwrap();
    assert_eq!(db::story_reads(&pool, "s1").await.unwrap().len(), 1);
    db::set_read(&pool, "s1", a, false).await.unwrap();
    assert!(db::story_reads(&pool, "s1").await.unwrap().is_empty());
    let progress = db::progress(&pool).await.unwrap();
    let s1 = progress.iter().find(|p| p.story_id == "s1").unwrap();
    assert_eq!(
        (s1.total, s1.approved, s1.waiting, s1.outdated),
        (2, 0, 1, 0)
    );

    // An import changes the English at s1:5 and s2:7: the decisions go stale.
    sqlx::query(
        "UPDATE translators.story_lines SET en = 'Hi.', edit_key = 'Hi.' WHERE en = 'Hello.'",
    )
    .execute(&pool)
    .await
    .unwrap();
    db::mark_outdated(&pool).await.unwrap();
    let mut lines = tdb::story_lines(&pool, "en", "s2", true).await.unwrap();
    let (_, outdated) = edits::attach(&pool, "s2", &mut lines).await.unwrap();
    assert_eq!(lines[0].status, "outdated");
    assert_eq!(outdated[0].edit_key, "Hello.");
    assert_eq!(
        db::edit_rows(&pool, Some(a)).await.unwrap()[0].state,
        "outdated"
    );
    // It comes back: the mark goes.
    sqlx::query(
        "UPDATE translators.story_lines SET en = 'Hello.', edit_key = 'Hello.' WHERE en = 'Hi.'",
    )
    .execute(&pool)
    .await
    .unwrap();
    db::mark_outdated(&pool).await.unwrap();
    assert_eq!(
        db::edit_rows(&pool, Some(a)).await.unwrap()[0].state,
        "proposed"
    );

    drop_db(pool, name).await;
}

#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn approvals_progress_and_export_rows() {
    use backend::translators::export;
    let (pool, name) = fresh_db().await;
    let lead = user(&pool, "lead").await;
    let a = user(&pool, "anna").await;
    line(&pool, "s1", 1, 0, "Hello.", "Привет.").await;
    line(&pool, "s1", 2, 1, "Bye.", "Пока.").await;
    line(&pool, "s1", 3, 2, "Yes.", "Да.").await;
    let at = |l| place("s1", l);

    // A proposal approved for its entry, the game's Russian checked, a one-place proposal approved there.
    let p = db::upsert_proposal(
        &pool,
        "Hello.",
        &at(1),
        "Здравствуй.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    db::approve_key(
        &pool,
        "Hello.",
        "proposal",
        Some(p),
        "Здравствуй.",
        &at(1),
        lead,
    )
    .await
    .unwrap();
    db::approve_key(&pool, "Bye.", "game", None, "Пока.", &at(2), lead)
        .await
        .unwrap();
    let c = db::upsert_proposal(&pool, "Yes.", &at(3), "Ага.", "own", true, None, a)
        .await
        .unwrap();
    db::approve_context(&pool, "Yes.", c, &at(3), lead, true)
        .await
        .unwrap();

    let s1 = db::progress(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.story_id == "s1")
        .unwrap();
    assert_eq!((s1.total, s1.approved, s1.waiting), (3, 3, 0));
    let mut lines = tdb::story_lines(&pool, "en", "s1", true).await.unwrap();
    edits::attach(&pool, "s1", &mut lines).await.unwrap();
    assert!(lines.iter().all(|l| l.status == "approved"));

    // For the game: only the proposal (the game's Russian checked never goes); the one-place one to context.
    let rows = export::rows(&pool, false).await.unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| (r.edit_key.as_str(), r.text.as_str()))
            .collect::<Vec<_>>(),
        vec![("Hello.", "Здравствуй.")]
    );
    let ctx = export::context_rows(&pool, false).await.unwrap();
    assert_eq!((ctx[0].text.as_str(), ctx[0].ord), ("Ага.", Some(2)));

    // Withdrawn: back to waiting, and in the review export.
    db::withdraw_key(&pool, "Hello.", &at(1), lead)
        .await
        .unwrap();
    let s1 = db::progress(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.story_id == "s1")
        .unwrap();
    assert_eq!((s1.approved, s1.waiting), (2, 1));
    let review = export::rows(&pool, true).await.unwrap();
    assert_eq!(review[0].edit_key, "Hello.");
    let logged: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM translators.approval_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(logged, 4);

    // A pack release marks what is approved now (the one-place proposal), once.
    let r1 = export::mark_release(&pool, "1.0.30", None, lead)
        .await
        .unwrap();
    let r2 = export::mark_release(&pool, "1.0.31", None, lead)
        .await
        .unwrap();
    let all = export::releases(&pool).await.unwrap();
    let count = |id| {
        all.iter()
            .find(|r| r.id == id)
            .map(|r| (r.dictionary, r.context))
            .unwrap()
    };
    assert_eq!(count(r1), (0, 1));
    assert_eq!(count(r2), (0, 0), "nothing new");
    let got = db::key_edits(&pool, &["Yes.".to_owned()]).await.unwrap();
    assert_eq!(got[0].proposals[0].released_in.as_deref(), Some("1.0.30"));
    drop_db(pool, name).await;
}

/// Comparing versions: an import that brings a new Russian keeps the one it
/// replaced, a rewritten proposal knows its previous text, and the line's
/// history lists every step newest first with the text one step back.
#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn history_of_a_line() {
    use backend::translators::import::{self, lines::Line};
    let (pool, name) = fresh_db().await;
    let lead = user(&pool, "lead").await;
    let a = user(&pool, "anna").await;
    let built = |ru: &str| import::Built {
        cn_pairs: Default::default(),
        genders: Vec::new(),
        cn_only: Vec::new(),
        stories: vec![(
            "s1".to_owned(),
            vec![
                Line {
                    line: 1,
                    part: 0,
                    kind: "dialog",
                    speaker_en: String::new(),
                    speaker_ru: None,
                    en: "Hello.".to_owned(),
                    ru_game: Some(ru.to_owned()),
                    ru_game_source: None,
                    ru_game_match: None,
                    plugin_role: None,
                    ru_dict: None,
                    speaker_cn: None,
                    cn: None,
                    speaker_gender: None,
                    sova: None,
                    artem: None,
                    ai: None,
                    arktr_match: None,
                    edit_key: "Hello.".to_owned(),
                    tm_key: None,
                    ru_old: None,
                },
                Line {
                    line: 2,
                    part: 0,
                    kind: "dialog",
                    speaker_en: String::new(),
                    speaker_ru: None,
                    en: "Bye.".to_owned(),
                    ru_game: Some("Пока.".to_owned()),
                    ru_game_source: None,
                    ru_game_match: None,
                    plugin_role: None,
                    ru_dict: None,
                    speaker_cn: None,
                    cn: None,
                    speaker_gender: None,
                    sova: None,
                    artem: None,
                    ai: None,
                    arktr_match: None,
                    edit_key: "Bye.".to_owned(),
                    tm_key: None,
                    ru_old: None,
                },
            ],
        )],
        chars: Vec::new(),
        sova_notes: Vec::new(),
        names_ru: Vec::new(),
        texts: backend::translators::texts::Texts::default(),
        tm_only: Vec::new(),
        summary: import::ImportSummary::default(),
    };
    let keys = ["Hello.".to_owned(), "Bye.".to_owned()];
    let t0 = chrono::Utc::now() - chrono::Duration::days(2);

    // The first import and a repeat of it change nothing.
    import::store(&pool, "en", t0, &built("Привет."))
        .await
        .unwrap();
    import::store(&pool, "en", t0, &built("Привет."))
        .await
        .unwrap();
    assert!(db::ru_before(&pool, &keys).await.unwrap().is_empty());

    // A new pack: only the changed entry keeps its old Russian.
    let t1 = chrono::Utc::now() - chrono::Duration::days(1);
    import::store(&pool, "en", t1, &built("Здравствуй."))
        .await
        .unwrap();
    let before = db::ru_before(&pool, &keys).await.unwrap();
    assert_eq!(before.len(), 1);
    assert_eq!(before["Hello."].0, "Привет.");
    assert_eq!(before["Hello."].1.timestamp(), t1.timestamp());

    // Anna proposes, rewrites; the lead approves.
    let here = place("s1", 1);
    let p = db::upsert_proposal(
        &pool,
        "Hello.",
        &here,
        "Добрый день.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    let got = db::key_edits(&pool, &keys[..1]).await.unwrap();
    assert_eq!(got[0].proposals[0].previous_text, None, "never rewritten");
    db::rewrite_proposal(&pool, p, "Добрый вечер.", "own", a)
        .await
        .unwrap();
    let got = db::key_edits(&pool, &keys[..1]).await.unwrap();
    assert_eq!(
        got[0].proposals[0].previous_text.as_deref(),
        Some("Добрый день.")
    );
    db::approve_key(
        &pool,
        "Hello.",
        "proposal",
        Some(p),
        "Добрый вечер.",
        &here,
        lead,
    )
    .await
    .unwrap();
    // A proposal for another place only stays out of this place's history.
    line(&pool, "s2", 9, 0, "Hello.", "Здравствуй.").await;
    db::upsert_proposal(
        &pool,
        "Hello.",
        &place("s2", 9),
        "Салют.",
        "own",
        true,
        None,
        a,
    )
    .await
    .unwrap();

    let events = db::history(&pool, "Hello.", "Hello.", &here, Some("Здравствуй."))
        .await
        .unwrap();
    let steps: Vec<(&str, Option<&str>, Option<&str>)> = events
        .iter()
        .map(|e| (e.kind.as_str(), e.before.as_deref(), e.text.as_deref()))
        .collect();
    assert_eq!(
        steps,
        vec![
            ("approve", None, Some("Добрый вечер.")),
            ("proposal", Some("Добрый день."), Some("Добрый вечер.")),
            ("proposal", Some("Здравствуй."), Some("Добрый день.")),
            ("game", Some("Привет."), Some("Здравствуй.")),
        ]
    );
    let there = db::history(
        &pool,
        "Hello.",
        "Hello.",
        &place("s2", 9),
        Some("Здравствуй."),
    )
    .await
    .unwrap();
    assert!(
        there
            .iter()
            .any(|e| e.context && e.text.as_deref() == Some("Салют.")),
        "the one-place proposal shows at its own place"
    );
    drop_db(pool, name).await;
}

/// The "recommended" rule is B until the lead switches it, for the whole team.
#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn recommend_rule_setting() {
    let (pool, name) = fresh_db().await;
    let lead = user(&pool, "lead").await;
    assert_eq!(tdb::recommend_rule(&pool).await.unwrap(), "B");
    tdb::set_recommend_rule(&pool, "A", lead).await.unwrap();
    assert_eq!(tdb::recommend_rule(&pool).await.unwrap(), "A");
    tdb::set_recommend_rule(&pool, "B", lead).await.unwrap();
    assert_eq!(tdb::recommend_rule(&pool).await.unwrap(), "B");
    drop_db(pool, name).await;
}

/// The list of every text: stored by the import's transaction, searched by a
/// part of the English or the Russian, with the section and state filters.
#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn texts_are_stored_and_searched() {
    use backend::translators::texts::dto::TextQuery;
    use backend::translators::texts::{self, TextPlace, TextRow};
    let (pool, name) = fresh_db().await;
    let lead = user(&pool, "lead").await;
    let a = user(&pool, "anna").await;
    let row =
        |key: &str, en: &str, ru: Option<&str>, sections: &[&'static str], role: Option<&str>| {
            TextRow {
                edit_key: key.to_owned(),
                en: en.to_owned(),
                ru: ru.map(str::to_owned),
                file: ru.map(|_| "11_ui.txt".to_owned()),
                plugin_role: role.map(str::to_owned),
                ru_plugin: None,
                sections: sections.to_vec(),
                places: 1,
                ru_old: None,
                tm_entries: 0,
                tm_variants: 0,
            }
        };
    let rows = vec![
        row(
            "Ursus",
            "Ursus",
            Some("Урсус"),
            &["operators", "story"],
            Some("operator"),
        ),
        row(
            "You bunch... aren't from Ursus...",
            "You bunch... aren't from Ursus...",
            Some("Вы, ребята... не из Урсуса..."),
            &["story"],
            None,
        ),
        row(
            "Ursus Slug",
            "<i>Ursus</i> Slug",
            Some("Урсусский слизень"),
            &["enemies"],
            None,
        ),
        row(
            "Excursus",
            "Excursus",
            Some("Отступление"),
            &["other"],
            None,
        ),
        row("Ёлка_100%", "Ёлка_100%", None, &["items"], None),
    ];
    let places = vec![TextPlace {
        edit_key: "Ursus".to_owned(),
        section: "operators",
        object_id: "char_1".to_owned(),
        object_en: "Ursus".to_owned(),
        field: "name".to_owned(),
        idx: 0,
        note: String::new(),
        ord: 0,
        of_key: None,
        cn: None,
        tm_key: None,
        ru: None,
    }];
    line(
        &pool,
        "s1",
        4,
        0,
        "You bunch... aren't from Ursus...",
        "Вы, ребята... не из Урсуса...",
    )
    .await;
    let mut tx = pool.begin().await.unwrap();
    texts::db::store(&mut tx, "en", &rows, &places)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // A second load replaces the first.
    let mut tx = pool.begin().await.unwrap();
    texts::db::store(&mut tx, "en", &rows, &places)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(texts::db::indexed(&pool, "en").await.unwrap(), 5);

    let find = |q: TextQuery| {
        let pool = pool.clone();
        async move {
            let (total, hits) = texts::db::search(&pool, "en", &q).await.unwrap();
            (
                total,
                hits.into_iter().map(|h| h.edit_key).collect::<Vec<_>>(),
            )
        }
    };
    let q = |s: &str| TextQuery {
        q: s.to_owned(),
        ..TextQuery::default()
    };
    // By the English, any case; tags do not get in the way. The exact text
    // first, then whole words (the game's names before the story's lines),
    // then the rest.
    assert_eq!(
        find(q("URSUS")).await,
        (
            4,
            vec![
                "Ursus".to_owned(),
                "Ursus Slug".into(),
                "You bunch... aren't from Ursus...".into(),
                "Excursus".into()
            ]
        )
    );
    // A text that starts with the query comes before one that only holds it.
    assert_eq!(
        find(q("urs")).await.1,
        vec![
            "Ursus".to_owned(),
            "Ursus Slug".into(),
            "Excursus".into(),
            "You bunch... aren't from Ursus...".into()
        ]
    );
    // The objects named by the query: by the English or the Russian name.
    for query in ["urs", "Урсус"] {
        let objects = texts::db::object_hits(&pool, "en", query, None)
            .await
            .unwrap();
        assert_eq!(objects.len(), 1, "{query}");
        assert_eq!(
            (objects[0].section.as_str(), objects[0].id.as_str()),
            ("operators", "char_1")
        );
        assert_eq!(objects[0].ru.as_deref(), Some("Урсус"));
    }
    assert!(
        texts::db::object_hits(&pool, "en", "urs", Some("enemies"))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        texts::db::object_hits(&pool, "en", "u", None)
            .await
            .unwrap()
            .is_empty()
    );
    // By the Russian; ё = е; `%` and `_` are ordinary characters.
    assert_eq!(find(q("урсусский")).await.1, vec!["Ursus Slug".to_owned()]);
    assert_eq!(find(q("елка_100%")).await.1, vec!["Ёлка_100%".to_owned()]);
    assert_eq!(find(q("100_")).await.0, 0);
    // Whole words only.
    let whole = find(TextQuery {
        whole: true,
        ..q("ursus")
    })
    .await;
    assert_eq!(whole.0, 3);
    assert!(!whole.1.contains(&"Excursus".to_owned()));
    // The filters.
    assert_eq!(
        find(TextQuery {
            section: Some("enemies".into()),
            ..q("ursus")
        })
        .await
        .1,
        vec!["Ursus Slug".to_owned()]
    );
    assert_eq!(
        find(TextQuery {
            status: Some("untranslated".into()),
            ..q("")
        })
        .await
        .1,
        vec!["Ёлка_100%".to_owned()]
    );
    assert_eq!(
        find(TextQuery {
            status: Some("plugin".into()),
            ..q("")
        })
        .await
        .1,
        vec!["Ursus".to_owned()]
    );
    let key = "You bunch... aren't from Ursus...";
    let p = db::upsert_proposal(
        &pool,
        key,
        &place("s1", 4),
        "Вы не из Урсуса?",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    assert_eq!(
        find(TextQuery {
            status: Some("proposed".into()),
            ..q("")
        })
        .await
        .1,
        vec![key.to_owned()]
    );
    assert_eq!(
        find(TextQuery {
            status: Some("unchecked".into()),
            ..q("")
        })
        .await
        .0,
        4
    );
    db::approve_key(
        &pool,
        key,
        "proposal",
        Some(p),
        "Вы не из Урсуса?",
        &place("s1", 4),
        lead,
    )
    .await
    .unwrap();
    assert_eq!(
        find(TextQuery {
            status: Some("proposed".into()),
            ..q("")
        })
        .await
        .0,
        0
    );
    let (_, hits) = texts::db::search(
        &pool,
        "en",
        &TextQuery {
            status: Some("approved".into()),
            ..q("")
        },
    )
    .await
    .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].status, "approved");
    // A found text comes with its places: the game data's, then the story's.
    assert_eq!(hits[0].at[0].story_id.as_deref(), Some("s1"));
    let (_, ursus) = texts::db::search(
        &pool,
        "en",
        &TextQuery {
            whole: true,
            section: Some("operators".into()),
            ..q("ursus")
        },
    )
    .await
    .unwrap();
    assert_eq!(ursus[0].at[0].object_id.as_deref(), Some("char_1"));
    assert_eq!(ursus[0].at[0].field.as_deref(), Some("name"));
    // Paging.
    let page = find(TextQuery {
        limit: Some(2),
        offset: Some(1),
        ..q("ursus")
    })
    .await;
    assert_eq!(
        page,
        (
            4,
            vec![
                "Ursus Slug".to_owned(),
                "You bunch... aren't from Ursus...".into()
            ]
        )
    );

    // A text outside the story is edited as the text itself: one translation everywhere.
    let slug = EditPlace::text("Ursus Slug");
    let at = db::place_line(&pool, &slug)
        .await
        .unwrap()
        .expect("a text place");
    assert_eq!(at.ru_game.as_deref(), Some("Урсусский слизень"));
    assert!(at.sova.is_none());
    assert!(
        db::place_line(&pool, &EditPlace::text("No such text"))
            .await
            .unwrap()
            .is_none()
    );
    let id = db::upsert_proposal(
        &pool,
        "Ursus Slug",
        &slug,
        "Урсусская слизь",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    let e = db::key_edits(&pool, &["Ursus Slug".to_owned()])
        .await
        .unwrap();
    assert_eq!(e[0].proposals[0].id, id);
    assert!(e[0].proposals[0].place.is_text());
    assert_eq!(
        db::key_ru_game(&pool, "Ursus Slug")
            .await
            .unwrap()
            .as_deref(),
        Some("Урсусский слизень")
    );
    // Places: the list's count for a text outside the story, the story's where it is more.
    let counts = db::place_counts(&pool, &["Ursus".to_owned(), key.to_owned()])
        .await
        .unwrap();
    assert_eq!(counts.get("Ursus"), Some(&1));
    assert_eq!(counts.get(key), Some(&1));
    let listed = db::places(&pool, "Ursus", 10).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].section, "operators");
    assert_eq!(listed[0].object_en.as_deref(), Some("Ursus"));
    // My edits show its English and Russian from the list.
    let mine = db::edit_rows(&pool, Some(a)).await.unwrap();
    let row = mine.iter().find(|r| r.proposal.id == id).unwrap();
    assert_eq!(row.en, "<i>Ursus</i> Slug");
    assert_eq!(row.ru_game.as_deref(), Some("Урсусский слизень"));
    // Not outdated while the list holds its English.
    db::mark_outdated(&pool).await.unwrap();
    let e = db::key_edits(&pool, &["Ursus Slug".to_owned()])
        .await
        .unwrap();
    assert!(!e[0].proposals[0].outdated);
    // The export takes its Russian from the list.
    db::approve_key(
        &pool,
        "Ursus Slug",
        "proposal",
        Some(id),
        "Урсусская слизь",
        &slug,
        lead,
    )
    .await
    .unwrap();
    let out = backend::translators::export::rows(&pool, false)
        .await
        .unwrap();
    let r = out.iter().find(|r| r.edit_key == "Ursus Slug").unwrap();
    assert_eq!(r.ru_game.as_deref(), Some("Урсусский слизень"));
    assert!(!backend::translators::export::for_plugin(
        r.plugin_role.as_deref()
    ));
    assert!(backend::translators::export::for_plugin(Some("operator")));
    assert!(!backend::translators::export::for_plugin(Some(
        "ambiguous:story"
    )));
    drop_db(pool, name).await;
}

/// A text pages long (an operator's file) is proposed, voted on, commented,
/// approved and approved again: its key is too long for a b-tree. Its place
/// names it by the md5 of its English. The archives' objects are the
/// operators, named by the operator's own name.
#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn a_long_text_is_edited() {
    use backend::translators::edits::dto::LONG_KEY;
    use backend::translators::texts::{self, TextPlace, TextRow};
    let (pool, name) = fresh_db().await;
    let lead = user(&pool, "lead").await;
    let a = user(&pool, "anna").await;
    // Random-looking text: it must not compress into a short index entry.
    let long: String = (0..1500)
        .map(|i| format!("{:x} ", (i * 2_654_435_761_u64) % 1_000_003))
        .collect::<String>()
        .trim()
        .to_owned();
    assert!(long.len() > 6_000 && long.len() > LONG_KEY);
    let row = |key: &str, ru: &str, section: &'static str| TextRow {
        edit_key: key.to_owned(),
        en: key.to_owned(),
        ru: Some(ru.to_owned()),
        file: Some("11_ui.txt".to_owned()),
        plugin_role: None,
        ru_plugin: None,
        sections: vec![section],
        places: 1,
        ru_old: None,
        tm_entries: 0,
        tm_variants: 0,
    };
    let at = |key: &str, section: &'static str, field: &str, note: &str| TextPlace {
        edit_key: key.to_owned(),
        section,
        object_id: "char_1".to_owned(),
        object_en: "Amiya".to_owned(),
        field: field.to_owned(),
        idx: if field == "name" { 0 } else { 1 },
        note: note.to_owned(),
        ord: 0,
        of_key: None,
        cn: None,
        tm_key: None,
        ru: None,
    };
    let rows = vec![
        row("Amiya", "Амия", "operators"),
        row(&long, "Очень длинный текст.", "archives"),
    ];
    let places = vec![
        at("Amiya", "operators", "name", ""),
        at(&long, "archives", "file.text", "V1"),
    ];
    let mut tx = pool.begin().await.unwrap();
    texts::db::store(&mut tx, "en", &rows, &places)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // The archives' object is the operator, by its id, with the operator's Russian name.
    let objects = texts::db::objects(&pool, "en", "archives").await.unwrap();
    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].id, "char_1");
    assert_eq!(objects[0].ru.as_deref(), Some("Амия"));
    assert_eq!(objects[0].total, 1);
    let card = texts::db::object_texts(&pool, "en", "archives", "char_1")
        .await
        .unwrap();
    assert_eq!(card.len(), 1);
    assert_eq!(card[0].note, "V1");

    // The place names the long entry by its md5; a short one by its English.
    let here = EditPlace::text_by_md5(&long, &card[0].hit.key_md5);
    let named = here.edit_key.clone().unwrap();
    assert!(named.starts_with("md5:") && named.len() == 36);
    assert_eq!(
        EditPlace::text_by_md5("Amiya", "0").edit_key.as_deref(),
        Some("Amiya")
    );
    let found = db::place_line(&pool, &here).await.unwrap().unwrap();
    assert_eq!(found.edit_key, long);
    assert_eq!(found.ru_game.as_deref(), Some("Очень длинный текст."));

    let ru = "Перевод. ".repeat(700);
    let ru = ru.trim();
    let id = db::upsert_proposal(&pool, &long, &here, ru, "own", false, None, a)
        .await
        .unwrap();
    // Written again: the same proposal (one per author and entry).
    let again = db::upsert_proposal(&pool, &long, &here, "Короче.", "own", false, None, a)
        .await
        .unwrap();
    assert_eq!(id, again);
    db::set_agreement(
        &pool,
        &db::Vote {
            key: &long,
            variant: "proposal",
            proposal: Some(id),
            place: None,
            text: None,
        },
        lead,
        true,
    )
    .await
    .unwrap();
    db::add_comment(
        &pool,
        &long,
        &here,
        &db::NewComment {
            text: "Проверить имя.",
            quote: None,
            kind: "remark",
            variant: None,
            proposal_id: None,
            variant_text: None,
        },
        a,
    )
    .await
    .unwrap();
    db::approve_key(&pool, &long, "proposal", Some(id), "Короче.", &here, lead)
        .await
        .unwrap();
    // Approved again: the entry keeps one approval.
    db::approve_key(
        &pool,
        &long,
        "game",
        None,
        "Очень длинный текст.",
        &here,
        lead,
    )
    .await
    .unwrap();
    let e = db::key_edits(&pool, std::slice::from_ref(&long))
        .await
        .unwrap();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].proposals.len(), 1);
    assert_eq!(e[0].proposals[0].agreements.len(), 1);
    assert_eq!(e[0].comments.len(), 1);
    assert_eq!(e[0].approval.as_ref().unwrap().variant, "game");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM translators.approvals")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
    let objects = texts::db::objects(&pool, "en", "archives").await.unwrap();
    assert_eq!(objects[0].approved, 1);

    // "A separate translation is needed here": a proposal for one place of the game data.
    use backend::translators::edits::dto::GameHere;
    let amiya = EditPlace::text("Amiya");
    let its_name = GameHere {
        section: "operators".to_owned(),
        object_id: "char_1".to_owned(),
        object_en: Some("Amiya".to_owned()),
        field: "name".to_owned(),
        idx: 0,
    };
    assert!(
        db::game_place_exists(&pool, "Amiya", &its_name)
            .await
            .unwrap()
    );
    let elsewhere = GameHere {
        object_id: "char_2".to_owned(),
        ..its_name.clone()
    };
    assert!(
        !db::game_place_exists(&pool, "Amiya", &elsewhere)
            .await
            .unwrap()
    );
    let only = db::upsert_proposal(
        &pool,
        "Amiya",
        &amiya,
        "Амия-тян",
        "own",
        true,
        Some(&its_name),
        a,
    )
    .await
    .unwrap();
    // The same author may still propose for every place; both live side by side.
    let all = db::upsert_proposal(&pool, "Amiya", &amiya, "Эмия", "own", false, None, a)
        .await
        .unwrap();
    assert_ne!(only, all);
    // Written again for the same place: the same proposal.
    let again = db::upsert_proposal(
        &pool,
        "Amiya",
        &amiya,
        "Амия!",
        "own",
        true,
        Some(&its_name),
        a,
    )
    .await
    .unwrap();
    assert_eq!(only, again);
    let e = db::key_edits(&pool, &["Amiya".to_owned()]).await.unwrap();
    let p = e[0].proposals.iter().find(|p| p.id == only).unwrap();
    assert!(p.context);
    assert_eq!(p.here.as_ref(), Some(&its_name));
    assert!(
        e[0].proposals
            .iter()
            .find(|p| p.id == all)
            .unwrap()
            .here
            .is_none()
    );
    // It goes to only_here.tsv, never to the dictionaries or the story's lines.
    let asked = backend::translators::export::only_here_rows(&pool, false)
        .await
        .unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].text, "Амия!");
    assert_eq!(asked[0].ru_game.as_deref(), Some("Амия"));
    assert_eq!(
        backend::translators::export::only_here_place(&asked[0]),
        "Оперативник › Amiya [char_1] › name"
    );
    for review in [false, true] {
        assert!(
            backend::translators::export::context_rows(&pool, review)
                .await
                .unwrap()
                .is_empty()
        );
    }
    let review = backend::translators::export::rows(&pool, true)
        .await
        .unwrap();
    assert!(review.iter().all(|r| r.text != "Амия!"));
    // The object's progress counts proposals for every place only.
    let ops = texts::db::objects(&pool, "en", "operators").await.unwrap();
    assert_eq!(ops[0].waiting, 1);
    db::delete_proposal(&pool, all).await.unwrap();
    let ops = texts::db::objects(&pool, "en", "operators").await.unwrap();
    assert_eq!(ops[0].waiting, 0);
    db::mark_outdated(&pool).await.unwrap();
    db::withdraw_key(&pool, &long, &here, lead).await.unwrap();
    assert!(
        db::history(&pool, &long, &long, &here, Some("Очень длинный текст."))
            .await
            .unwrap()
            .len()
            >= 4
    );
    drop_db(pool, name).await;
}

#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn a_rejected_proposal_leaves_the_line_until_rewritten() {
    let (pool, name) = fresh_db().await;
    let a = user(&pool, "anna").await;
    let lead = user(&pool, "lena").await;
    line(&pool, "s1", 5, 0, "Hello.", "Привет.").await;
    let key = "Hello.".to_owned();
    let id = db::upsert_proposal(
        &pool,
        &key,
        &place("s1", 5),
        "Здравствуй.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    let target = db::decision_target(&pool, id).await.unwrap().unwrap();
    assert!(!target.rejected && !target.approved);
    db::set_rejected(&pool, id, &key, &place("s1", 5), true, Some("не так"), lead)
        .await
        .unwrap();
    // Gone from the line, still in the author's list with the reason.
    let edits = db::key_edits(&pool, std::slice::from_ref(&key))
        .await
        .unwrap();
    assert!(edits.iter().all(|e| e.proposals.is_empty()));
    let rows = db::edit_rows(&pool, Some(a)).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].state, "rejected");
    assert_eq!(rows[0].proposal.reject_reason.as_deref(), Some("не так"));
    // Writing it again makes it a proposal again.
    db::upsert_proposal(
        &pool,
        &key,
        &place("s1", 5),
        "Здравствуйте.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    let rows = db::edit_rows(&pool, Some(a)).await.unwrap();
    assert_eq!(rows[0].state, "proposed");
    assert!(rows[0].proposal.rejected_by.is_none());
    drop_db(pool, name).await;
}

#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn the_old_pack_is_a_variant_where_the_textmap_has_no_translation() {
    let (pool, name) = fresh_db().await;
    let lead = user(&pool, "lead").await;
    let a = user(&pool, "anna").await;
    // The textmap has the line with no translation; the old pack had one.
    line(&pool, "s1", 1, 0, "Hello.", "Привет.").await;
    sqlx::query("UPDATE translators.story_lines SET ru_old = ru_game, ru_game = NULL, tm_key = 'k' WHERE line = 1")
        .execute(&pool)
        .await
        .unwrap();
    // And one the textmap translated: there the old pack is no variant.
    line(&pool, "s1", 2, 1, "Bye.", "Пока.").await;
    sqlx::query(
        "UPDATE translators.story_lines SET ru_old = 'Прощай.', tm_key = 'k2' WHERE line = 2",
    )
    .execute(&pool)
    .await
    .unwrap();

    let one = db::place_line(&pool, &place("s1", 1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(one.variant("old").map(String::as_str), Some("Привет."));
    let two = db::place_line(&pool, &place("s1", 2))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(two.variant("old"), None);

    // Approved as it is, and proposed from.
    db::approve_key(
        &pool,
        "Hello.",
        "old",
        None,
        "Привет.",
        &place("s1", 1),
        lead,
    )
    .await
    .unwrap();
    db::upsert_proposal(
        &pool,
        "Bye.",
        &place("s1", 2),
        "До встречи.",
        "old",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    let mut lines = tdb::story_lines(&pool, "en", "s1", true).await.unwrap();
    let edits = edits::attach(&pool, "s1", &mut lines).await.unwrap().0;
    assert_eq!(lines[0].ru_old.as_deref(), Some("Привет."));
    assert_eq!(lines[0].status, "approved");
    let hello = edits.iter().find(|e| e.edit_key == "Hello.").unwrap();
    assert_eq!(hello.approval.as_ref().unwrap().variant, "old");
    let bye = edits.iter().find(|e| e.edit_key == "Bye.").unwrap();
    assert_eq!(bye.proposals[0].source, "old");
    drop_db(pool, name).await;
}

/// Пункт 27: one proposal = one place. Lines keyed by their place (the import's
/// `place_key`) with the same English: a proposal at one stays there; the other
/// gets its own; a place whose English changed outdates its own edits only; the
/// export writes the majority's text to the dictionaries and the other place to
/// the bundles' list.
#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn one_proposal_is_one_place() {
    use backend::translators::{export, import};
    let (pool, name) = fresh_db().await;
    let a = user(&pool, "anna").await;
    let lead = user(&pool, "lead").await;
    line(&pool, "s1", 1, 0, "Hello.", "Привет.").await;
    line(&pool, "s2", 7, 0, "Hello.", "Привет.").await;
    line(&pool, "s3", 2, 0, "Hello.", "Привет.").await;
    import::fill_place_keys(&pool, "en").await.unwrap();

    let mut s1 = tdb::story_lines(&pool, "en", "s1", true).await.unwrap();
    assert_eq!(s1[0].edit_key, "line:s1#1.0");
    assert_eq!(s1[0].text_key, "Hello.");
    let p1 = db::upsert_proposal(
        &pool,
        &s1[0].edit_key,
        &place("s1", 1),
        "Здравствуй.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    edits::attach(&pool, "s1", &mut s1).await.unwrap();
    assert_eq!(s1[0].status, "proposed");
    assert_eq!(s1[0].places, 3, "the places of the same English");
    // The other places have none.
    let mut s2 = tdb::story_lines(&pool, "en", "s2", true).await.unwrap();
    let (e2, _) = edits::attach(&pool, "s2", &mut s2).await.unwrap();
    assert_eq!(s2[0].status, "unchecked");
    assert!(e2.is_empty());
    // «Тот же английский ещё в N местах»: the places, each with its key.
    let listed = db::places(&pool, "Hello.", 10).await.unwrap();
    let keys: Vec<&str> = listed.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, ["line:s1#1.0", "line:s2#7.0", "line:s3#2.0"]);
    let p2 = db::upsert_proposal(
        &pool,
        "line:s2#7.0",
        &db::place_of_key(&pool, "line:s2#7.0").await.unwrap(),
        "Здравствуй.",
        "own",
        false,
        None,
        a,
    )
    .await
    .unwrap();
    assert_ne!(p1, p2);
    let at: (String, i32) =
        sqlx::query_as("SELECT story_id, line FROM translators.proposals WHERE id = $1")
            .bind(p2)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(at, ("s2".to_owned(), 7));
    let text_key: Option<String> =
        sqlx::query_scalar("SELECT text_key FROM translators.proposals WHERE id = $1")
            .bind(p2)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(text_key.as_deref(), Some("Hello."));

    // The export: two places say «Здравствуй.», one «Привет, привет.».
    for (key, text) in [
        ("line:s1#1.0", "Здравствуй."),
        ("line:s2#7.0", "Здравствуй."),
        ("line:s3#2.0", "Привет, привет."),
    ] {
        let at = db::place_of_key(&pool, key).await.unwrap();
        db::approve_key(&pool, key, "proposal", None, text, &at, lead)
            .await
            .unwrap();
    }
    let (rows, context, _) = export::collect(&pool, false).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].edit_key, "Hello.");
    assert_eq!(rows[0].text, "Здравствуй.");
    assert_eq!(context.len(), 1);
    assert_eq!(context[0].story_id, "s3");
    assert_eq!(context[0].text, "Привет, привет.");

    // The English changes at s2 only: its edits are outdated, s1's are not.
    sqlx::query(
        "UPDATE translators.story_lines SET en = 'Hello there.', edit_key = 'Hello there.'
         WHERE story_id = 's2'",
    )
    .execute(&pool)
    .await
    .unwrap();
    db::mark_outdated(&pool).await.unwrap();
    let outdated: Vec<(String, bool)> = sqlx::query_as(
        "SELECT edit_key, outdated_at IS NOT NULL FROM translators.approvals ORDER BY edit_key",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        outdated,
        [
            ("line:s1#1.0".to_owned(), false),
            ("line:s2#7.0".to_owned(), true),
            ("line:s3#2.0".to_owned(), false)
        ]
    );
    drop_db(pool, name).await;
}

/// Пункт 27, stage 4: edits made before it (keyed by the English, `by_place`
/// false) move to their places — a proposal for all places into one per place
/// as a batch, with its votes and comments; one for a single place to its own
/// key; an approval «as in the game» per place by what the game shows there now.
#[tokio::test]
#[ignore = "creates and drops a database on the local Postgres"]
async fn old_edits_move_to_their_places() {
    use backend::translators::{edits::moving, import};
    let (pool, name) = fresh_db().await;
    let a = user(&pool, "anna").await;
    let b = user(&pool, "boris").await;
    let lead = user(&pool, "lead").await;
    line(&pool, "s1", 1, 0, "Hello.", "Привет.").await;
    line(&pool, "s2", 7, 0, "Hello.", "Привет.").await;
    line(&pool, "s3", 2, 0, "Hello.", "Здрасьте.").await;
    line(&pool, "s1", 5, 1, "Bye.", "Пока.").await;
    line(&pool, "s5", 1, 0, "cn:s5#1.0", "Машинный.").await;
    // A text whose game Russian is gone (the textmap has none), the old pack had one.
    sqlx::query(
        "INSERT INTO translators.story_lines (server, story_id, line, part, ord, kind, en, ru_game, ru_old, edit_key)
         VALUES ('en', 's6', 1, 0, 0, 'dialog', 'Armed Man', NULL, 'Вооружённый', 'Armed Man')",
    )
    .execute(&pool)
    .await
    .unwrap();
    import::fill_place_keys(&pool, "en").await.unwrap();
    let old = |sql: &'static str| sqlx::query(sql);
    for q in [
        "INSERT INTO translators.proposals (id, edit_key, text, source, author_id, story_id, line, part, by_place)
         VALUES (1001, 'Hello.', 'Здравствуй.', 'own', $1, 's2', 7, 0, FALSE)",
        "INSERT INTO translators.proposals (id, edit_key, text, source, author_id, story_id, line, part, context, approved_by, approved_at, by_place)
         VALUES (1002, 'Hello.', 'Хай.', 'own', $2, 's3', 2, 0, TRUE, $3, NOW(), FALSE)",
        "INSERT INTO translators.proposal_versions (proposal_id, text, source, author_id) VALUES (1001, 'Здравствуй.', 'own', $1)",
        "INSERT INTO translators.agreements (edit_key, proposal_id, user_id, variant, by_place) VALUES ('Hello.', 1001, $2, 'proposal', FALSE)",
        "INSERT INTO translators.comments (edit_key, text, author_id, story_id, line, part, kind, proposal_id, by_place)
         VALUES ('Hello.', 'Слишком официально?', $2, 's2', 7, 0, 'remark', 1001, FALSE)",
        "INSERT INTO translators.comments (edit_key, text, author_id, story_id, line, part, kind, by_place)
         VALUES ('Bye.', 'Заметка.', $1, 's1', 5, 0, 'note', FALSE)",
        "INSERT INTO translators.approvals (edit_key, text, approved_by, story_id, line, part, variant, by_place)
         VALUES ('Hello.', 'Привет.', $3, 's1', 1, 0, 'game', FALSE)",
        "INSERT INTO translators.approvals (edit_key, text, approved_by, story_id, line, part, variant, by_place)
         VALUES ('cn:s5#1.0', 'Машинный.', $3, 's5', 1, 0, 'ai', FALSE)",
        "INSERT INTO translators.approvals (edit_key, text, approved_by, story_id, line, part, variant, by_place)
         VALUES ('Armed Man', 'Вооружённый', $3, 's6', 1, 0, 'game', FALSE)",
        "INSERT INTO translators.proposals (id, edit_key, text, source, author_id, story_id, line, part, by_place)
         VALUES (1003, 'Gone line.', 'Ушло.', 'own', $1, 's9', 1, 0, FALSE)",
    ] {
        old(q).bind(a).bind(b).bind(lead).execute(&pool).await.unwrap();
    }

    let s = moving::run(&pool).await.unwrap();
    assert_eq!(s.proposals, 1);
    // s3 has Boris's own proposal (only here): Anna's goes to s1 and s2.
    assert_eq!(s.proposal_places, 3);
    assert_eq!(s.context, 1);
    assert_eq!(s.approvals, 2);
    assert_eq!(
        s.already, 1,
        "the CN-only line's approval is its place's already"
    );
    assert_eq!(s.game_old, 1);
    // s1 and s2 show «Привет.» (the game approved), s3 has its own approval.
    assert_eq!(s.game_same, 2);
    assert_eq!(s.approval_taken, 1);
    assert_eq!(s.unmoved, 1);
    let rows: Vec<(i64, String, String, Option<i64>)> = sqlx::query_as(
        "SELECT id, edit_key, text, batch_id FROM translators.proposals
         WHERE author_id = $1 AND by_place ORDER BY edit_key",
    )
    .bind(a)
    .fetch_all(&pool)
    .await
    .unwrap();
    let keys: Vec<&str> = rows.iter().map(|r| r.1.as_str()).collect();
    assert_eq!(keys, ["line:s1#1.0", "line:s2#7.0", "line:s3#2.0"]);
    // The original stays at its own line; the copies share a batch.
    let own = rows.iter().find(|r| r.1 == "line:s2#7.0").unwrap();
    assert_eq!(own.0, 1001);
    assert!(rows.iter().all(|r| r.3.is_some() && r.3 == own.3));
    let versions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM translators.proposal_versions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(versions, 3);
    let votes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM translators.agreements WHERE by_place AND variant = 'proposal'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(votes, 3);
    let comments: Vec<(String, Option<i64>)> = sqlx::query_as(
        "SELECT edit_key, proposal_id FROM translators.comments WHERE by_place ORDER BY edit_key",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(comments.len(), 4);
    assert!(
        comments
            .iter()
            .any(|c| c.0 == "line:s1#5.0" && c.1.is_none())
    );
    // Boris's proposal for s3 is approved there; the lines show it.
    let approvals: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT edit_key, variant, text FROM translators.approvals ORDER BY edit_key",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        approvals,
        [
            ("cn:s5#1.0".into(), "ai".into(), "Машинный.".into()),
            ("line:s1#1.0".into(), "game".into(), "Привет.".into()),
            ("line:s2#7.0".into(), "game".into(), "Привет.".into()),
            ("line:s3#2.0".into(), "proposal".into(), "Хай.".into()),
            ("line:s6#1.0".into(), "old".into(), "Вооружённый".into()),
        ]
    );
    let mut s3 = tdb::story_lines(&pool, "en", "s3", true).await.unwrap();
    edits::attach(&pool, "s3", &mut s3).await.unwrap();
    assert_eq!(s3[0].status, "approved");
    // The game's text changes at s2: its «as in the game» is outdated, s1's is not.
    sqlx::query("UPDATE translators.story_lines SET ru_game = 'Приветик.' WHERE story_id = 's2'")
        .execute(&pool)
        .await
        .unwrap();
    db::mark_outdated(&pool).await.unwrap();
    let outdated: Vec<(String, bool)> = sqlx::query_as(
        "SELECT edit_key, outdated_at IS NOT NULL FROM translators.approvals WHERE variant = 'game' ORDER BY edit_key",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        outdated,
        [("line:s1#1.0".into(), false), ("line:s2#7.0".into(), true)]
    );
    // A second run moves nothing; what it could not place is listed again.
    let again = moving::run(&pool).await.unwrap();
    assert_eq!(
        again.proposals + again.context + again.approvals + again.comments,
        0
    );
    let left = moving::moved(&pool).await.unwrap();
    assert_eq!(left.items.len(), 1);
    assert_eq!(left.items[0].reason, "place_gone");
    assert_eq!(left.summary.unwrap().proposals, 0);
    drop_db(pool, name).await;
}
