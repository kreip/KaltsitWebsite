# Для переводчиков (translators' section)

The ArknightsRU translation team's workplace at `/translators`: the story and the
game's other texts as EN | RU | CN, proposals, the translators' approvals and the export for the pack. The Russian column is what the game shows now:
the `translation` of Kolooo's textmap (see «The textmap»); the old pack (XUnity dictionaries `11_ui.txt`,
`12_story.txt`, `13_names.txt` and the RichTextFix plugin's built-in catalog) is only the «Старый пак» variant. Sova's
and the AI's variants (from arktr) are shown to signed-in translators only.

Code: `backend/src/translators/`, `frontend/src/components/translators/`,
`frontend/src/lib/translators/`, `frontend/src/routes/translators*.tsx`.
Tables: Postgres schema `translators` (own migrations, `translators._migrations`).

## Local run

1. Machine-local files (not committed):

   `docker-compose.override.yml` in the repo root:

   ```yaml
   services:
       backend:
           environment:
               SERVERS: "en"
               # Development sign-in: remove the line to switch it off.
               TRANSLATORS_DEV_LOGIN: "1"
           volumes:
               - /path/to/BepInEx/Translation/ru/Text:/data/translators/ru-text:ro
               - /path/to/BepInEx/plugins/ArknightsLocalization:/data/translators/plugin:ro
               - /path/to/arktr:/data/translators/arktr:ro
   ```

   `.env` in the repo root (so plain `docker compose` picks all three files):

   ```
   COMPOSE_FILE=docker-compose.yml:translators/compose.yml:docker-compose.override.yml
   ```

2. Build and start: `docker compose up -d --build`
3. Import (re-runnable, about 3 minutes, 4 with a textmap; replaces the section's rows, reads the sources only):
   `./translators/import.sh`, or "Run import" on the Admin tab
4. Open http://localhost:3000/translators

## The Chinese original

The import reads the CN client's data from a folder the site's own tools fill — never the CN
server of the site (it would keep all of it in memory): `assets/output/cn`, mounted as
`TRANSLATORS_CN_DIR=/data/output/cn` (`translators/compose.yml`). To fill or refresh it:

    cd assets
    docker run --rm --user $(id -u):$(id -g) -v $PWD/ArkAssets:/data/ArkAssets -v $PWD/output:/data/output kaltsit-assets download.sh cn 6 gamedata
    docker run --rm --user $(id -u):$(id -g) -v $PWD/ArkAssets:/data/ArkAssets -v $PWD/output:/data/output kaltsit-assets unpacker extract -i /data/ArkAssets/cn -o /data/output/cn --gamedata -j 8

(~110 MB to download, ~0.6 GB unpacked), then an import. Without the folder the Chinese is
arktr's, as before.

- **The story** (`import/cn.rs`): the CN script at the story's own path, its displayed lines
  paired with the EN ones — in order where both show the same kinds in the same order (almost
  every story), else by an alignment of lines of one kind that prefers the same line number and
  a speaker whose CN name the corpus pairs with the EN one. A line left unpaired keeps arktr's
  Chinese, if any, never a wrong one. The CN speaker's name comes along.
- **Game sections** (`texts/gamedata.rs::cn_texts`): the CN tables read by the same code as the
  EN ones; a place takes the Chinese of the same record, field, number and note (skill level,
  elite phase, voice set), the n-th text of a field the n-th where notes tell nothing. It is kept
  per place (`text_places.cn`, migration t024): one English may stand with different Chinese.
  A speaker's name takes the CN name its lines pair with. The skill levels' dictionary entries,
  the other tables' texts and the stages (the CN client's `stage_table` does not decode with the
  site's schemas: they are older than the client) have none.
- On screen: View → Chinese on the Story, Search and Game sections tabs.

## The textmap (the game's Russian)

Kolooo's textmap is one JSON list of every text of the game, each by its address (`key`) with the English, the
Chinese, the speaker and the game's Russian (`translation`, empty where the pack has none). Once there is one, the
import takes «Русский (в игре)» from it and nowhere else; the old pack (dictionaries 11/12/13 and the plugin's catalog)
is read only for the «Старый пак» variant (`ru_old`) — a line or a text the textmap lacks (a sticker, an option it does
not list, a skill level's line) shows no «в игре», only «Старый пак». Without a textmap the import works as before:
the dictionaries are the game's text, and there is nothing to export.

- **Upload**: an admin, Admin tab → «Обслуживание» → «Загрузить textmap». The file goes up in 8 MiB parts (a lost
  part is sent again), is kept in the volume `translators-textmap` (`TRANSLATORS_TEXTMAP_DIR`, set in
  `translators/compose.yml`) as `textmap.json`, the one before as `textmap.prev.json`, and the import starts by
  itself (about 4 minutes). Without a file the import works as before, from the old pack.
- **Keys**: `story:gamedata/story/<path>.json:block:<id>` is the script's line `id + 1`; `:choice:<id>:<n>` an option
  (part `n + 1`), `:subtitle:`, `:multiline:`, `:note:` (an interlude's picture name), `story:<path>.json:<n>` an old
  numeric key (shown as it is, at the story's end), `story:speaker:<hash>` a speaker's name, `<table>:<path…>` a text of
  the game data (matched by its English and the record's id in the key; the rest become «Интерфейс и прочее» places
  named by the key). A literal `\n` becomes a line break. The 81 stories the site's library lacks are stories
  `tm:<path>` (with `:` for `/`), in their own groups after the library's on the Story tab.
- **Shared entries**: one entry many places show — a class (`string_map:CHARACTER_PROFESSION_*`), a subclass
  (`uniequip_table:subProfDict:<id>:subProfessionName`), a base skill (`building_data:buffs:<buffId>:…`; the game
  data names each place's entry) and a speaker's name (`story:speaker:<hash>`, at every scene it speaks in). Every
  such place has that key as its own: an edit from any card goes to the one entry, the card and the editor say
  «Общая запись — изменится везде (N мест)». After an import, edits made at a place's own key (`at:…`) move to the
  textmap key it has now (an identical copy is merged).
- **Shown**: the Story tab, the search and the cards show the textmap's translation (in a card, the one at that
  place); an empty one reads «В textmap перевода нет».
- **«Старый пак»**: where the textmap has no translation and the old pack had one, it stands under it as a variant
  (`old`): «Утвердить», «Предложить на его основе», agree, comment. «Утвердить старый пак…» (next to «Утвердить
  совпадающие с игрой…») approves it for this story, the whole chapter or a game section, with a tick per line; lines
  with errors or proposals start unticked; an entry the textmap translates anywhere is not offered.
- **Export**: the textmap itself with our translations put in (see «Export»); an approved «Старый пак» is
  written where the textmap's translation is empty.
- **Notes** (`:note:` keys, the names of an interlude's pictures, `bg_*`, `cutin_*`…) are not shown and never edited;
  the export leaves them alone (the import's summary counts them, `hiddenNotes`).

## Translation progress (public)

`/translators/progress` («Прогресс перевода»; the «Русификатор» menu and the footer link to it) is for
everyone, signed in or not: «Последние изменения» (a date and a line, the latest first), **Stories** —
the main story, the side stories (intermezzi among them) and the story collections, each chapter the
library's own picture (`GroupCard`) with its Russian name — and **Operators**: portrait, name and the
columns of the team's sheet «Трекер личных дел» (Personal file, Modules X / Y / Δ / α-β, Operator
records 1 and 2; «—» where the operator has no such module or record), with a name search (Russian or
English) and status and class filters. Each status is «нет перевода», «в работе» or «в игре».

The statuses are **set by hand** and tied to nothing else in the section: a translator or an admin
sees a drop-down at each card and cell and the «Добавить запись в изменения» form on the same page.
They live in `translators.tracker_statuses` (no row is «нет перевода») and `translators.tracker_changes`
(migration t027, `backend/src/translators/tracker.rs`; `GET /api/translators/tracker` for anyone,
`PUT …/tracker/status`, `POST` / `DELETE …/tracker/changes` for a translator or an admin). The chapters
come from the story library, the operators from the game data (playable and obtainable: no reserve or
event-only operators), so a new one shows by itself with «нет перевода».

A story card is wide, 2–4 to a row by the screen's width (the kit's `Card`, the page up to 1800 px):
the chapter's picture on the left — the library's ticket (`GroupCard` with `noSpec`: no line of counts
under it) — and on the right «Глава N: русское название» (an event: the name alone), the English under
it, and the status. The Russian name is the team's: the sheet **«Трекер сюжетов»** of the glossary's
workbook (English in A, Russian in B, «Episode N:» / «Эпизод N:» dropped, of «А | Б» the first), read
with the glossary («Обновить глоссарий», the import) into `translators.glossary_titles` (t032); else a
glossary term written as the group's name (Stultifera Navis → «Корабль дураков»); else the old pack's.

**Pictures locally.** The cards draw the game's Story Collection art (`textures/spritepack/mixstory_*`,
the key visual and the title logotype) and the Archives pictures (`story_review_*`). The `gamedata`
download profile carries no pictures, so the server has no `bannerUrl` / `titleImageUrl` and every card
is a black plate with its name in letters. The site in production takes them from its object store.
To have them locally (18 bundles, ~55 MB; 175 MB unpacked):

    cd ~/kaltsitwebsite/assets
    docker run --rm --user $(id -u):$(id -g) -v $PWD/ArkAssets:/data/ArkAssets kaltsit-assets downloader --server en --savedir /data/ArkAssets/en download --all --include "spritepack/mixstory_,spritepack/story_review_chapter_bg_,spritepack/story_review_mini_activity_bg_"
    mkdir -p /tmp/art-in/spritepack /tmp/art-out
    cp ArkAssets/en/spritepack/mixstory_*.ab ArkAssets/en/spritepack/story_review_*.ab /tmp/art-in/spritepack/
    docker run --rm --user $(id -u):$(id -g) -v /tmp/art-in:/in -v /tmp/art-out:/out kaltsit-assets unpacker extract -i /in -o /out --image -j 4
    cp -r /tmp/art-out/textures output/en/
    cd .. && docker compose restart backend

A page loads ~180 pictures from the backend, which a local browser reaches from the Docker network,
not loopback: past the request limit the rest fail and the cards go black again. The local
`docker-compose.override.yml` exempts that network: `RATE_LIMIT_EXEMPT_IPS: "172.16.0.0/12"`.

## Development sign-in

Off unless the backend has `TRANSLATORS_DEV_LOGIN=1`. When on, `/translators/dev-login`
signs in as a local account (`dev-translator`) that is a member of the section. The
regular game-account sign-in is not touched. With it on, the Admin tab's Maintenance lists
**Test edits** — every proposal and approval of `dev-translator` — with tick boxes and "Delete
selected" (an approved one is withdrawn first), for cleaning the local base after a check
(`GET /api/translators/admin/test-edits`, `POST …/test-edits/delete`).

## Russian

The section speaks the site's language. Its own Russian ships with the page
(`frontend/src/components/translators/translators.ru.json`); the site runs in Russian once the
`ru` locale is switched on in the admin panel (the header's language switch then offers
Русский, the pages live under `/ru/…`). The Russian of what stands around the section (the
header, the menus, the sign-in dialog, the shared buttons: `backend/src/translators/site-ru.json`)
is loaded into the site's translations by the backend itself at every start — keys with no
Russian yet and keys whose Russian the loader itself wrote (no author: a change of the file,
such as «Операторы» → «Оперативники», reaches the site), so a translation made in the admin
panel is never overwritten, except the section's own menu item — and again by "Refresh site
texts" on the Admin tab. The game's word for an operator is «оперативник»: the section and the
site's menus say so. A key the
site's catalog does not know yet (the frontend's `bun run i18n:sync` has not run) is skipped
and counted. The admin panel's value of a section key wins over the shipped file only when it
differs from the English source.

`site-ru.json` holds the whole site's interface (8,200 keys, ~0.75 MB), the game's terms as the
pack and the glossary write them (классы, АТК / ЗАЩ / СОП / ХП, ОН, СКОР, ОВ, рассудок, орундум, чистый
орундум…); the site is called «Мьюлсис» in Russian. Only the changelog's release notes
(`changelog.note.*`, the developers' history) stay English. The file goes in with the backend
binary and is written to the database with one SQL statement at start, so the body limit of
`/api/admin/i18n/sync` does not apply to it. That limit holds for the English catalog the
frontend sends with `bun run i18n:sync`: it outgrew axum's default 2 MiB, so the route takes up
to 8 MiB (`app/routes/i18n/mod.rs`). The keys must be synced before the loader can write their
Russian.

## The site's pictures

The mascot is Muelsyse (`char_249_mlyss`), all from the game's data: the logo, the favicon, the
PWA and Apple icons are her head and shoulders from the story sprite `avg_249_mlyss_1`; the home
page's key visual is her elite 2 art on a blurred copy of itself; the three round portraits
(`public/home/myrtle_*.png`, the old names kept) are her story expressions. Myrtle's files are
kept out of git in `translators/local-tools/old-branding/`.

## Deploying

No Python, no scripts: the backend applies the section's migrations and loads the site texts
at start; then one import (the Admin tab's "Run import", or `./translators/import.sh` with the
service key) and "Refresh glossary" on the Glossary tab. `./translators/role.sh <uid> admin`
makes the first admin; everything else is the Admin tab.

## Members and roles

**The first admin** (once, after the first deploy; the user must have signed in to the site once):
`./translators/role.sh <uid> admin`. Everything else — requests, roles, removing members — is the
**Admin** tab.

Every signed-in user of the site sees «Русификатор» in the menu. One who is not a member
(`translators.members`) reads the section **read only**, as "Only as in the game" always on: the
Story, Search and Game sections tabs with the game's text, the English and the Chinese. The backend
leaves the rest out of what it sends them (`routes::require_reader`, `routes::for_guest`): the
translators' and the machine's variants, the proposals, approvals, remarks, notes, history, Sova's
footnotes and glossary sheet; the Glossary, Edits and Admin tabs are not shown. Above the tabs
"Request access" (once sent: "Request under review", disabled). Signed out: "No access".

One role per member:

- `user` — sees the section, proposes, agrees, remarks;
- `translator` — also approves and rejects proposals, exports the approved lines for the game;
- `admin` — all of it, marks the approved lines as released in a pack version, and the
  **Admin** tab: requests for access, the members with their roles, the statistics, "Run
  import" (with its step and the last run's summary) and "Refresh site texts".

An admin accepts the
request with a role (or declines it) on the Admin tab, changes a member's role or removes a
member there (never their own: the section keeps an admin). From the command line (the user
must have signed in to the site once; the command replaces the role):

    ./translators/role.sh <uid> [user|translator|admin]

Migration t018 turned the old roles into these: `maintainer` (or `admin`) → `admin`, `editor` →
`translator`, every other member → `user`.

## Every text in one list

The import also builds `translators.texts`: one row per entry (the English an edit is
keyed by) for the story, the game data by section (operators, enemies, stages, items,
archives) and every other entry of the pack's dictionaries and the plugin's catalog,
with the game data places of each (`translators.text_places`: operator › skill 2 ›
description). `GET /api/translators/texts` searches it by a part of the English or the
Russian (any case, ё = е), with filters by section and state.

The page's **Search** tab (`/translators?tab=search&q=…`) is the same search with the
story table's actions in the results (`GET /api/translators/search`). A text that stands
in the story is edited at its first story line; any other as the text itself — the
place `storyId = "@text"` with the entry's English in `editKey` — one translation
everywhere. The query and the filters are in the address, so a search is a link.

In the results a place of the game data is named in words (`Interface and other › Medals`,
never the table's name: that shows on hover); "N more" unfolds every place of the text.

## Game sections

The **Game sections** tab (`/translators?tab=sections&sec=…&obj=…`) is the Story tab for the
texts outside the story: a section (operators, enemies, stages, items, archives) and one of its
objects for a chapter and a story; the object's texts as the same table, `Field | Russian as
in the game | English`, in the order the game shows them, with the same actions. A text is
edited as the text itself (`storyId = "@text"`): one translation wherever its English
stands. `GET /api/translators/objects?section=` lists a section's objects with their
progress, `GET /api/translators/objects/lines?section=&object=` gives one object's texts.
An operator is one record of the game data (its id); elsewhere several records under one
name (a stage and its challenge mode) are one object, named by the English name.
«Interface and other» has no objects: it is the search over that section.

The tab's last section, **Archives**, is an operator at a time: the file's parts, the
operator records (name and introduction, with a link to the record's story on the Story
tab), the modules' and outfits' stories, the voice lines by the game's order. A text longer
than 600 characters or 8 lines is folded to a few lines until clicked (in the search too).

Where several texts of a card share a field («Talent 1 · description» at each elite phase),
each says what tells it apart: the import notes it per place (`text_places.note`: `E2+P6`
elite 2 with potential 6, `S1,…,S7` skill levels, `M3` mastery, `T2` a module's stage, `C` a
stage's challenge mode, `#…` a code of the game) and the card words it. Records of one name
with the very same texts are one object in the picker; different ones show their first text
the others lack.

## Search order and selected text

The search answers best first: the query as the whole English or Russian, then as whole
words, then at the start, then anywhere; among equals the game's names and terms before the
story's lines, then the shorter text. A text pages long (over ~1,900 bytes) is only ever
"holds the query": Postgres keeps it compressed apart from its row and unpacking it for
every test of the sort key tripled the time. Above the texts: the operators, enemies, items
and stages whose name answers the query, each with a link to its card.

A word or phrase selected in any table (a double click, a drag; the blanks and punctuation at its edges are
dropped — `edges.ts`, and so is a selection wrapped in a tag in the editor, where a double click also shows the
word alone selected) opens a small menu: find it
everywhere (the Search tab), find it in the glossary, or suggest it for the glossary. A
suggestion (`translators.glossary_suggestions`; English, Russian, note, the line it was
noticed in) shows in a list of its own on the Glossary tab, where a translator accepts or
declines it. The team's sheet is never written from the site.

## The glossary and an approved line

An approved line (its entry, or a one-place proposal at it) counts as checked for every
glossary term the sheet has not changed since the approval: no cross under the line, a
gray "approved" check instead, counted as holding the form in the Glossary tab's
consistency, and lending no "as in the game" variant. The import keeps when each term's
Russian last changed (`glossary_terms.changed_at`, carried over between downloads by the
row's English); a term changed after the approval is checked again and says so. The
Glossary tab recounts in the background after every approval.

A term of several words shows the game's whole phrase in "As in the game", the words that
are not the glossary's marked. Beside a variant with a cross, "Replace with the glossary's
form" (`POST /api/translators/glossary/{id}/fix`) lists the lines, each with the text it
would get and a tick box (ticked at first; "Tick all" / "Untick all"), and writes one proposal
per entry for the ticked lines only. Only the term's word changes, the rest of the line stays
as written.

**Case forms** (`glossary/matcher.rs::paradigm`): simple rules give a word's singular cases —
names and nouns in `-ия` (Амия: Амии, Амию, Амией), nouns in `-ние` / `-тие` (Воссоединение:
Воссоединения, Воссоединении), `-а` (Маргарита: Маргариты, Маргарите…),
`-я` (Зоя: Зои, Зое, Зою, Зоей), a consonant (Рэндолл: Рэндолла, Рэндоллу, Рэндоллом,
Рэндолле), adjectives in `-ый`, `-ое`, `-ая`. A line holding one of them holds the glossary's
form (no "form not found"). The replacement puts the glossary's stem with the game word's
ending found among those rules, only when the two stems are the same word spelled differently;
the nominative is never put in for another case ("У Зоя царапина"): a word whose case the rules
cannot tell is "check by hand", and so is a word that may also be another glossary word's case
(«Зои» / «Зое» while «Зоя» is a term: Zoey's name or Зоя's genitive / dative — `fix::may_be_oblique`,
the glossary's words known while a plan is worked out).
A stem matches only with an ending after it (or an adjective's suffix and ending: «урсусский» for
«Урсус»; `matcher::stem_match`): «Доберманн» is not «Доберман». A word in `-ь` (Чэнь), `-о`, `-и`… has no rules: only the
glossary form's own ending counts, and a word that never declines is put in as it is.
**A term inside a longer name** (`matcher::Finder::find`): a class's name (the classes' sheet)
after a capitalised word is part of that name — «Royal Guard», «Redsteel Guard», «Yulin Guard»
are not the class Guard (a sentence's opener «The Guard», a possessive «Amiya's Guard» are); a
one-word key that opens an order («Guard this place», «Silence them») is not the term. A longer
term of the glossary wins over a shorter one as before. In the Russian a variant is a word of the
same root only with an ending, a participle's «н» or an adjective's suffix after it
(`fix::same_root`): «гвардии» is not «Гвард».

In the replace dialog a "check by hand" line has a box for its new text: typing ticks it, and its
proposal gets the text as written (`LinePick.text`).

A glossary form that never changes with the case — Latin or digits («Friston-3»), or words that keep one form —
replaces the found run whole, as it is (`fix::invariable`): «Фристон-3» → «Friston-3», «У Фристона-3» →
«У Friston-3»; a lone part elsewhere («Фристон видел сны») is left. A phrase variant is shown as the game writes
it, its punctuation kept («Фристон-3», not «Фристон 3»).

A failed download is kept as a code (`offline`, `forbidden`, `changed:…`) and worded on the
page.

## Replacing a word everywhere

A saved proposal that changed one word of its text into another (`Бибек` → `Байбик`; not a
change of ending, `Бибек` → `Бибека`: `wordSwap.ts`) asks which other texts hold the old word
(`POST /api/translators/replace-word`): the story's and every other text, by the Russian they
stand with (the approved one, else the game's), up to 500. When some do, a toast offers
"Replace «Бибек» → «Байбик» in N more lines?"; "Show" opens the glossary's replace dialog with
those lines — the new word in the same case by the case rules (the proposal's words in any
case are first taken back to their nominatives), "check by hand" where the case is ambiguous
(`Амии`: genitive, dative or prepositional) — and writes my proposals for the ticked ones. A
glossary term whose Russian is the old word is named, with a link: the glossary may need
fixing (the sheet is never written from the site).

Proposals made by either replacement are one **batch** (`translators.proposal_batches`,
`proposals.batch_id`, migration t022): the Edits list shows it as one row — «Замена «Доберман» →
«Доберманн» · N записей · мест: M», its states — with "Approve all" / "Reject all" for a
translator; unfolded, its places are the usual rows (one is taken out by rejecting it, or by its
author deleting it).

**A draft is never lost** (`drafts.ts`): what one types in the proposal box is kept in this browser at every
change (`localStorage`, per place). Leaving or reloading the page, then opening the row again opens the editor
with the text and «Восстановлен черновик · Сбросить»; "Save" or "Cancel" deletes it. "Show the places" under
the box unfolds the table of places in the row, its links opening a new tab.

While one types a proposal, the box warns of a glossary term of the English whose form the text
lacks (`glossaryForm.ts`, the page's copy of the backend's rule).

## The game's tags

One parse of the markup (`frontend/src/components/translators/markup.ts`) serves the tables,
the editor and the checks. Spans: a game style `<@ba.vup>…</>`, a game term `<$ba.stun>…</>`,
a story paragraph `<p=1>…</>` (all closed by `</>`), Unity's `<i>`, `<b>`, `<u>`,
`<color=…>`, `<size=…>`; a substitution `{@nickname}`, `{0}`, `{atk:0%}` is a token; anything
else in angle brackets is text (`<Roadblock>`). The import lists every style and term with
the game's colour or the term's name and explanation, in the pack's Russian too
(`translators.tags`, `GET /api/translators/tags`).

A table never shows a tag spelled out: a style in its ink, a term as plain text (the
game shows it so) with the game's explanation on hover, a substitution (`{atk_scale:0%}`) as a chip as in the
editor — the game's Russian, the English, the proposals, the Edits list and the replace dialogs alike; a
comparison (`TextDiff.tsx`) keeps the tags' colours too (a dropped text's tags change nothing). In the editor a substitution is a chip (removed whole, inserted
with its button) and a tag a span typed into; the buttons under the box are the
substitutions and tags of the line's English: a tag's button wraps the selection, and with
the cursor inside a span "Remove the tag" drops both halves at once. Under the box, the
original's colour tags a translation lacks are said in gray (cosmetic: the text is whole); a tag the original
lacks, a broken tag, a substitution lost or added in the warning colour. The same test marks every variant.

"No highlight" (`markup.ts::lostHighlights`, `texts/problems.rs::lost_highlights`) is **not an error**:
the text is whole, and the RichTextFix plugin colours words back by its own rules (Kolooo's word rules,
not read by the site yet). It never shows as a mark in the rows, does not count in «every error» nor in
"Approve"'s question, and stays only as its own item of the Status filter. It counts a colour tag of
the English (`<@…>`, italics, `<color>`) the Russian lacks that the plugin's known behaviour (a style
over the whole text, a number, a style it does not know: `pluginStyles.ts` / `plugin_styles.rs`) does
not explain; a term `<$…>` never counts — the game shows its words plain.

**Admin › Tags** (`GET /api/translators/admin/tag-words`, `texts/tag_words.rs`): every English word or
phrase in a colour tag («moderately», «Arts damage»), in how many texts, the Russian stem the pack
writes for it where its text keeps the same tag (the n-th span of that style: «умеренн-», «урон
искусств»), and the plugin's rule — «неизвестно» until Kolooo's rules are connected; "Copy the list for
Kolooo" copies it as tab-separated text.

## Skill levels in the dictionary

The pack's dictionaries hold a skill description once per level with the numbers put in
("dealing 230% ATK … for 1.25 seconds"). The import ties such an entry to the skill
descriptions of the same shape (`texts/levels.rs`: tags dropped, every substitution and
number a `#`) and tells the level by the blackboard's values (`{atk_scale:0%}` → `230%`):
`text_places.field = 'skill.level'`, the note the level(s), `of_key` the template's entry.
The operator's card folds them under the skill's description ("N entries with the levels'
numbers"); the search names them «Skill 1 › skill level 4». An entry tied to nothing is
«Interface and other › Not tied» (the file name on hover). A name the pack writes by its record's code for the plugin (`char_487_bobb=Бобби` in
13_names.txt: the plugin shows the name by the code) stands at its record — «Оперативник › Bobbing › Имя
оперативника · запись плагина» (`texts::NAME_BY_CODE`, field `name.code`); its English is the record's name
(«Bobbing»), the code is its key and shows on hover. Replacing a word everywhere takes these entries too. A speaker's name the pack translates
stands at every scene it speaks in («Story › Speakers › chapter › scene», `text_places.field =
'speaker'`, the object the story). On my proposal for a template,
"Apply to the levels" (`POST /api/translators/proposals/{id}/levels`) writes my proposals
for the level entries with each level's numbers put in, the tags dropped where the entry
has none.

## Export

"Edits" → "Export…" → «Подготовить» builds the export from the textmap uploaded last and packs one archive (`.zip`)
for the pack's maintainer:

- `textmap.json`: the uploaded file **as it is** — the order of the entries, every field, the spacing, the escapes, a
  BOM — with only the `translation` of the decided places replaced. A line break is written as JSON's `\n`, quotes and
  backslashes escaped as JSON does, the rest as UTF-8 (the way the textmap writes them). An entry that holds the
  decided text already (a literal `\n` read as a break) is left byte for byte. With nothing to change the file is the
  uploaded one: the same sha256;
- `report.txt`: the source (name, upload date, sha256), the result (size, entries, sha256), the counts, then each
  changed entry — key, place in words (`Сюжет › история › реплика 12`, `Оперативник › Amiya [char_002_amiya] ›
  skill.description 2`, `Интерфейс и прочее › <table> › <rest of the key>`), before → after, who approved — and the
  places decided that the textmap has no entry for (not exported: options and stickers it lacks, game-data places
  without a key, names of speakers…).

Two modes: approved (for the game; translators and admins — the approved text at each place; «as in the game» writes
nothing) and every proposal for review (`REVIEW_` in the names; any member — at each place not approved, the proposal
with the most «согласен»). The dialog shows the counts, the size, the time and the sha256; `textmap.json` downloads with
the archive only (~250 MB, packed in the background), `report.txt` on its own too. The pack's maintainer marks «Вышло в
паке» after it: every approved textmap entry whose text is not the game's there yet.

**Check** (`the_real_textmap_round_trip`, `#[ignore]`, `TRANSLATORS_TEXTMAP_FILE=<file>`): no edits → the same sha256;
one edit → exactly one entry differs. On the site: upload the exported `textmap.json` on the Admin tab → the import
runs → the approved places show their text as «в игре», proposals, approvals, votes and comments stay as they were, and
a new export with no new decisions is that file byte for byte.

## XUnity dictionary and plugin format

The rules the import follows reading the old pack (checked against the pack's files and the game's loader). The
export no longer writes dictionaries.

**Load order.** XUnity.AutoTranslator reads every `*.txt` under
`BepInEx\Translation\ru\Text`, recursively, except `*resizer.txt` and the
`_Substitutions` / `_Preprocessors` / `_Postprocessors` files. The files are sorted by
full path, **descending**, case-insensitive; a file read later overwrites an earlier one
on the same key. So `11_ui.txt` beats `12_story.txt` and `13_names.txt`, and `00_*.txt`
files (`00_translators.txt`, `00_review_*.txt`, `00_arktr_*.txt`) are read last and win.
`14_new.txt` is read first: its keys are in no other file.

**Reading a line.** `key=value` with one unescaped `=`. Escapes: `\=` → `=`, `\\` → `\`,
`\n` → LF, `\r` → CR, `\uXXXX` → that character, `%3D` → `=`; any other `\x` stays as
written. `//` starts a comment — the line is ignored if it comes before the `=`. A line
whose start reads as a directive (`#set`, `#unset`, `#enable`…) is not a translation;
a key starting with `r:` / `sr:` is a regular expression. Empty keys and values are
ignored.

**The plugin's catalog.** `ArknightsLocalization.RichTextFix.dll` embeds a gzip-compressed
JSON object `{ role: { english: russian } }` (`story`, `skill`, `operator`, …,
`ambiguous:<role>` for texts it leaves in English, `id:*`). The import finds it by
scanning the DLL for gzip streams and keeping the one that decodes to that object; the
DLL is only read, never loaded. For a text with a role the plugin looks in its catalog
**before** the dictionaries. The
catalog is keyed by the plain English: tags and Arknights macros removed, literal
`\n` / `\r\n` turned into LF, spaces around LF removed, trimmed.

**Matching a story line to a dictionary entry.** Exactly first; then both sides
normalised: tags removed, every newline a space, `…` → `...`, every quote `"`, every dash
`-`, NBSP a space, spaces collapsed, `ё` → `е`, lower case.

**The glossary** (the team's Google Sheet, read as its xlsx export). Sheets are found by
name, case-insensitive (Sova's by its prefix: Excel cuts names at 31 characters); the
first row is a header; rows without Russian are skipped; cells are trimmed; an empty
sheet is not an error. `A / B` in a cell is several English keys for one Russian; on
Sova's sheet only, `A, B` → `X, Y` pair up when the counts match (else every key gets
the whole Russian); `Amiya (Guard)` is the key `Amiya` with the bracket shown beside it.
The sheets read (`glossary/parse.rs::SHEETS`): «Игровые персонажи», «Классы и подклассы»,
«Расы и не только», «Термины и прочее» (before 12.2026 «Различные термины», still read),
«Имена (NPC) и прочее», «Организации», «Страны, города и локации», «Украдено у Совы…» (may
be absent), and «Трекер сюжетов» for the tracker's chapter names. Every download stores the
workbook's sheets and the expected ones it did not find (`glossary_meta.sheets_found /
sheets_missing`, t033); «Глоссарий» and «Админ» → «Обслуживание» then say «Не найден лист
…: его строки не попали в глоссарий. Листы в таблице: …». A renamed sheet: add its new
name to the rule's `names`.
In a line, names (both name sheets), classes and races match only with the case as in the
glossary, «Термины и прочее» in any case; a longer term wins over a shorter one.
A one-word key that is also an everyday English word (`common_word`, t034: in the story it
stands in lower case in ≥ 5 lines and in at least as many lines as written — «will», «young»,
«guard», «may», «sharp»; worked out at every recount, `matcher::common_words`) is not the
term at the start of a sentence (after `.`, `!`, `?`, a quote, a dash, a colon, a tag; not
after «Mr.», «Dr.»…: «Will do.», «May I ask…») nor after another capitalised word («Royal
Guard», «Young Master»; not after a title or an address: «Captain Will», «Ask Will»). The Russian is
checked by word stem: one ending cut, the stem at least 3 letters, `ё` = `е`, quotes and
`ООО` ignored; a multi-word term word by word in a row; an indeclinable name by prefix.

## Editing

**One proposal = one place.** Every story line and every place of the game data has its own key
(`story_lines.place_key`, `text_places.place_key`, migration t030, filled by the import): the
textmap's key, else `line:<story>#<line>.<part>` (a story line), `cn:…` (a CN-only story),
`at:<section>:<object>:<field>:<n>:<md5 of the English, 12>` (game data); a text with no place is
`text:<md5 of the English>`; a key met twice gets `#2`, `#3`. Proposals, approvals, votes, comments
and «вышло в паке» are kept by that key (`edit_key`) with the English they were made for
(`text_key`); an edit whose place now shows another English is outdated, and an «as in the game»
approval is outdated when the game's text at its place changes. The checks (glossary, tags,
nickname, gender) are each place's own.

After saving, when the same English stands at other places, «Тот же английский ещё в N местах —
заменить и там?» lists them (where, the game's text, the new one, the English, the Chinese) with a
tick each — places approved already start unticked — and writes one proposal per ticked place
(`POST /api/translators/proposals/spread`); «Правки» shows them as one batch («Одно предложение в
нескольких местах…»). «Только здесь» closes the window. A word replaced and a glossary form put in
write one proposal per place as well.

**Edits made before** (keyed by the English; `by_place = false`) are moved once, by the import right
after it stores the lines (`edits/moving.rs`): a proposal for every place → one per place with its
versions, votes, comments and log, as one batch «Перенесено по местам»; one for a single place → its
line or field; a deleted one → its own place (the history); an approval → one per place, «as in the
game» becoming the old pack where the game shows nothing now, the game's text where it is the same,
else outdated («посмотреть»). Rows a CN-only story keyed by their place already are only marked. What
cannot move stays as it was (not shown on the lines) and is listed on the Admin tab («Перенос правок
на места», with the last move's counts; `GET /api/translators/admin/moved`); the next import tries
again.

The translators whose variants the import brings are listed with their authors' names in
`frontend/src/components/translators/translatorVariants.ts` (Sova is the first): a variant,
a proposal started from it and a comment show the author's name.
Storage test against a throwaway database:
`cargo test --test translators_edits_test -- --ignored`.

## The Edits list

Above the list, as on the other tabs: the **Status** drop-down with the counts — All, Proposed,
Approved, Rejected, Released in a pack (`EditRow.releasedIn`: the version the approved text went
out in), and Approved by another / Outdated when there are such — and the **View** menu (the eye):
**Compare** ("now" as its changes against "was") and, for a translator, **Everyone's edits**.

Compare (here, in History, on the tables) marks only the letters of a word changed by a few
(«Доберман» → «Доберманн»: the «н»); the game's tags are left out of it («tags changed» when
only they differ).

## Deciding in the Edits list

On the **Edits** tab a translator (or an admin) decides without opening the line: a click on a
proposal's state offers Approve / Reject (a reason is optional; the author sees it), Withdraw for
an approved one, Back to proposals for a rejected one. Tick boxes (Shift for a range, the header's
for every waiting proposal) and the "Selected: N · Approve · Reject" bar decide many at once
(`POST /api/translators/proposals/decisions`). A rejected proposal leaves the line and the
progress; its author rewriting it makes it a proposal again.

## A line folded and opened

A line of the Story, Search and Game sections tables is quiet until clicked (`openRows.tsx`):
it shows the text it stands with — the approved one, else the game's — the English and what is
wrong (the marks, a glossary term without its form; the term's English is marked in yellow), no
variants, proposals or buttons. A click on the row (not on a button or a link, not a selection,
not the double click that selects a word) opens it: the variants, the proposals, the comments
and every button, in sight without hovering. A second click or Esc folds it; the chevron in the
№ cell does the same from the keyboard. A link to a line (`#n-…`) opens it. "Open every line" in
the View menu (`open=1`) shows every row opened, the buttons on hover, as before.

A player's choices (Choice 1–3) open and fold together with the line they answer, the line just
before them.

An approved line shows only the approved text with one Withdraw (the game's old text and the
proposals are in its History; "a newer proposal" says one waits).

## The line's buttons

Each text carries its own buttons: the game's text (in the panel shown on hover), each proposal,
a translator's and the machine's variant. "Approve" on a text with errors (a glossary form missing, a broken tag, no player nickname, a
lost highlight, line breaks, ты / вы) asks first: «В тексте есть ошибки (N). Всё равно
утвердить?». The main decisions have a word and an icon —
**Approve** (✓) and, on a proposal, **Reject** (✗); on the approved one **Withdraw**. A
translator's or the machine's variant is approved at once. "Approve" on the game's text keeps it
as in the game and asks first when the line has proposals. Propose, remark, note, history and
agree are gray icons after a rule; "?" says what each means. The approved block says what was
approved ("the text as in the game", "the variant by <author>") and marks a newer proposal.

## View

The **View** button next to the filters (Story, Search, Game sections) holds the display
settings: the variants, compare, Chinese and the service rows (Story), **Only as in the game**
(`game=1` in the address): the game's text and the English, nothing else, and **Open every
line** (`open=1`). A translator's or the machine's variant equal to the game's text is not shown —
typography aside: spaces, «…» / «...», the kind of quotes and dashes (`LinesTable.tsx::sameText`,
`edits::status::same_text`); a translator's variant equal to the machine's is one block, «Сова ·
машинный перевод».

## Lines with nothing to translate

A text with no letter («.....», «...?», «—», a number; tags, `{…}` and `\n` aside) is not edited and
counts as **checked by the system**: «проверено (системой)» beside it, approved in every progress
and in the search's states, never waiting (`edits::status::editable`, the SQL function
`translators.lettered` and the generated columns `texts.lettered`, `story_lines.lettered`,
migration t023).

## Approve the lines that match the game

"Approve lines matching the game…" (a translator or an admin; Story: this story or the whole
chapter, Game sections: the section) lists the entries where every translator's and machine
variant at every place is the game's text (as above), with no live proposal and no approval, and
approves them as in the game after a look at the list (`POST /api/translators/approvals/matching`,
then the usual batch). A game section's texts have variants only where they stand in the story.

## Problems

A row is never yellow as a whole: the marks name the problem and a glossary term's English is
marked. The status filter counts a line by the text it stands with (as its folded row shows it:
the approved text once approved — then the glossary only when a term changed after the
approval — else the game's), with counts; a count not known yet shows no number, never "(0)";
the menu opens under its field. The problems (a nickname `{@nickname}` written as a word is «no player nickname», `nickname`, not
a broken tag): a glossary form not found, a broken tag (left open or broken, a stray
closer, a substitution `{…}` lost or added, a tag the English lacks), no highlight (the English
has a tag the Russian lacks, the text whole), line breaks, a proposal noticeably longer than the
game's text, ты / вы. The page works them out (`checks.ts`, `markup.ts::tagHealth`); for the
search the backend keeps them per text (`texts.problems`, migration t019, `texts/problems.rs`,
redone after every import and glossary download; `status=problems|glossary|brokenTag|noHighlight|
newlines|longer`, and the marks to look at `gender|addressCn`). `GET /api/translators/texts/summary` gives the overview above Search and Game
sections (texts, with Russian, checked) and each problem's count.

## Check the gender

Marks to look at, never errors (`texts/forms.rs` = `checks.ts`, the same test cases):

- **«Check the gender»** (`gender`): after «я» a past verb or a short adjective / participle of the gender the speaker
  is not («Я готов.» from Warmy). Nothing else is read: a noun or an adverb (`texts/not_verbs.txt` =
  `notVerbs.ts`: change both), a name («Я Гавиал»), a word past a full stop; «сам / сама», «один / одна» are skipped
  to the word after them. Also the Chinese 她 / 他 against «он» / «она» in the Russian.
- Each place is translated on its own (one proposal = one place), so a line operators of both genders say is checked
  at each place against its own speaker; the mark «one line for operators of different genders» is gone.

The genders are the operators' files' («[Gender] Male»; robots and «Unknown» have none). A story's speaker is an
operator by the EN name, or by the CN name of an operator the EN client has not got yet
(`import/genders.rs`; namesake NPCs in `NAMESAKES`); a change there takes an import.

The speaker column shows ♀ / ♂; on an operator's card and archives, and in Search, an operator's text names the
operator. A place's link opens the card in a new tab at its row (`#at-<field>-<number>-<entry's mark>`).

## Hints

Every hint of the section is the site's own: the kit `Tooltip` (a frame, padding, plain text; a tap
opens it where the element has no action of its own) through `Hint.tsx`, never the browser's
`title`; an explanation beside a field is the kit `InfoHint`.
