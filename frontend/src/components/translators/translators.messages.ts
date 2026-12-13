import { defineMessages, type MessageMap } from "#/lib/i18n/messages";

export const namespace = "translators";

export const messages = {
    "meta.title": {
        text: "Russifier",
        description: "Browser tab title of the translators' section (/translators, also /rusifikator).",
    },
    "meta.description": {
        text: "Story text side by side: English, Russian as the game shows it now, and Chinese.",
        description: "Search-engine description of the translators' section.",
    },
    "page.title": {
        text: "Russifier",
        description: "Page heading of the translators' section.",
    },
    "tabs.label": {
        text: "Section views",
        description: "Accessible name of the tab strip of the translators' section.",
    },
    "tabs.story": {
        text: "Story",
        description: "Tab of the translators' section: chapter, story and its lines.",
    },
    "tabs.glossary": {
        text: "Glossary",
        description: "Tab of the translators' section: the team's whole glossary, read from its Google Sheet.",
    },
    "access.title": {
        text: "No access",
        description: "Heading shown on the translators' section to anyone who is not a member of the translation team.",
    },
    "access.description": {
        text: "This section is for the Russian translation team. Sign in and ask the team to add your account.",
        description: "Line under the No access heading.",
    },
    "load.access": {
        text: "Couldn't check your access to the section.",
        description: "Load failure of the membership check of the translators' section.",
    },
    "picker.chapter": {
        text: "Chapter",
        description: "Label of the chapter (story group) search box.",
    },
    "picker.chapterPlaceholder": {
        text: "Search {count, plural, one {# chapter} other {# chapters}}",
        description: "Placeholder of the chapter search box; count is the number of chapters.",
    },
    "picker.chapterEmpty": {
        text: "No chapters match.",
        description: "Shown in the chapter search list when nothing matches the typed text.",
    },
    "picker.story": {
        text: "Story",
        description: "Label of the story select inside the chosen chapter.",
    },
    "picker.storyPlaceholder": {
        text: "Choose a story",
        description: "Story select before a story is chosen.",
    },
    "category.main": { text: "Main story", description: "Chapter kind in the chapter list." },
    "category.cnOnly": { text: "Only in the Chinese version", description: "Chapter kind in the chapter list: an event the EN client has not got yet." },
    "category.tmOnly": { text: "Not in the site's library", description: "Story picker: a group of stories the textmap has and the site's library does not (Integrated Strategies, April Fools…)." },
    "ru.noTextmap": {
        text: "No translation in the textmap",
        description: "Russian cell of a line the textmap has with an empty translation (the old pack's text may show as a variant).",
    },
    "cnOnly.title": { text: "Not in the English version yet", description: "Title above the table of a story only the CN client has." },
    "cnOnly.description": {
        text: "The lines are translated from the Chinese. Proposals and approvals stay out of the export for the pack (the game's dictionaries are keyed by the English): they wait for the Global release, and then move onto the English lines.",
        description: "Text above the table of a story only the CN client has.",
    },
    "cnOnly.notInGame": { text: "not in the game yet", description: "The Russian cell of a line of a story only the CN client has: the pack has no Russian for it." },
    "cnOnly.noEnglish": { text: "not yet", description: "The English cell of a line of a story only the CN client has." },
    "cnOnly.waiting": { text: "waits for Global", description: "Badge in the Edits list: an edit of a story only the CN client has, kept out of the export." },
    "category.side": { text: "Event", description: "Chapter kind in the chapter list." },
    "category.vignette": { text: "Side story", description: "Chapter kind in the chapter list." },
    "category.record": { text: "Operator record", description: "Chapter kind in the chapter list." },
    "category.is": { text: "Integrated Strategies", description: "Chapter kind in the chapter list." },
    "category.reclamation": { text: "Reclamation Algorithm", description: "Chapter kind in the chapter list." },
    "category.sideContent": { text: "Other", description: "Chapter kind in the chapter list." },
    "toggle.cn": {
        text: "Chinese",
        description: "Switch that shows the Chinese column of the table.",
    },
    "toggle.cnHint": {
        text: "The Chinese original.",
        description: "Second line under the Chinese switch.",
    },
    "toggle.service": {
        text: "Service",
        description: "Switch that shows script line numbers and the script's stage commands (scene, background, pause…) between the lines.",
    },
    "toggle.serviceHint": {
        text: "Music, background, who is on stage.",
        description: "Second line under the Service switch.",
    },
    "toggle.variants": {
        text: "Show variants",
        description: "Switch that shows the translators' and the machine's variants under each Russian line.",
    },
    "toggle.variantsHint": {
        text: "The translators' variants and machine translation.",
        description: "Second line under the Show variants switch.",
    },
    "book.back": {
        text: "Back to the section",
        description: "Button above the book view opened from the translators' section: returns to the same chapter and story.",
    },
    "book.open": {
        text: "Book view",
        description: "Link that opens the chosen story in the site's book view.",
    },
    "table.label": {
        text: "Lines of {story}",
        description: "Accessible name of the lines table; story is the story's title.",
    },
    "table.line": { text: "#", description: "Column: the line's number in the story (1, 2, 3…)." },
    "table.scriptLine": {
        text: "line {line}",
        description: "Under a line's number, and before a stage command, when Service is on: its line in the English script file.",
    },
    "table.speaker": { text: "Speaker", description: "Column: who says the line." },
    "gender.sign": {
        text: "{gender, select, f {Female (by the game’s data)} other {Male (by the game’s data)}}",
        description: "Tooltip of the ♀ / ♂ sign beside a speaker; gender is f or m.",
    },
    "table.en": { text: "English", description: "Column: the English text." },
    "table.ru": { text: "Russian (in game)", description: "Column: the Russian the game shows now." },
    "table.cn": { text: "Chinese", description: "Column: the Chinese original." },
    "table.summary": {
        text: "{count, plural, one {# line} other {# lines}}, {ru} with Russian",
        description: "Count above the lines table; ru is how many have a Russian text.",
    },
    "line.option": {
        text: "Choice {part}",
        description: "Badge of a reply option of the player's decision in the lines table.",
    },
    "line.subtitle": { text: "Caption", description: "Label of a subtitle text (shown over the scene) in the lines table." },
    "line.sticker": { text: "On-screen text", description: "Label of a sticker text in the lines table." },
    "ru.missing": {
        text: "No translation found",
        description: "Russian cell when no dictionary line matched the English text.",
    },
    "ru.lineByLine": {
        text: "Assembled line by line",
        description: "Note under a Russian text that was found one line at a time.",
    },
    "plugin.badge": {
        text: "Plugin",
        description: "Badge on a line whose Russian comes from the RichTextFix plugin's built-in catalog.",
    },
    "plugin.hint": {
        text: "Shown by the plugin: an edit may not take effect.",
        description: "Explanation behind the Plugin badge.",
    },
    "ambiguous.badge": {
        text: "Left in English",
        description: "Badge on a line the plugin deliberately shows untranslated.",
    },
    "ambiguous.hint": {
        text: "The game keeps this line in English on purpose.",
        description: "Explanation behind the Left in English badge.",
    },
    "service.label": {
        text: "Stage commands",
        description: "Accessible name of a gray separator row listing the script's stage commands between two lines.",
    },
    "terms.label": {
        text: "Glossary terms in this line",
        description: "Accessible name of the list of glossary terms found in a line's English.",
    },
    "terms.found": {
        text: "form found",
        description: "Mark beside a glossary term whose Russian form is in the line's Russian.",
    },
    "terms.notFound": {
        text: "form not found",
        description: "Mark beside a glossary term whose Russian form is not in the line's Russian (by word stem). Not an error.",
    },
    "terms.variant": {
        text: "glossary",
        description: "Mark beside a term from the sheet copied from a translator's own glossary: a variant, never checked.",
    },
    "hints.translator": {
        text: "{name}",
        description: "Label of a translator's variant of a line: the author's name (Sova).",
    },
    "hints.ai": { text: "Machine translation", description: "Label of the machine translation of a line." },
    "hints.old": {
        text: "Old pack",
        description: "Label of the old dictionaries' Russian of a line the textmap has with no translation: a variant to approve or propose from.",
    },
    "hints.dict": {
        text: "Dictionary (overridden by the plugin)",
        description: "Label of the dictionary's own Russian when the plugin shows a different one.",
    },
    "devLogin.link": {
        text: "Development sign-in",
        description: "Link to the development sign-in page, shown only when it is switched on.",
    },
    "empty.choose": {
        text: "Choose a chapter and a story.",
        description: "Shown before a story is chosen.",
    },
    "empty.notImported": {
        text: "The story text has not been imported yet.",
        description: "Shown when the section's database is empty.",
    },
    "empty.noLines": {
        text: "This story has no text lines.",
        description: "Shown for a story with nothing to translate.",
    },
    "load.index": {
        text: "Couldn't load the story list.",
        description: "Load failure of the chapter list.",
    },
    "load.lines": {
        text: "Couldn't load the story lines.",
        description: "Load failure of the lines table.",
    },
    "glossary.load": {
        text: "Couldn't load the glossary.",
        description: "Load failure of the Glossary tab.",
    },
    "glossary.copy": {
        text: "Copy downloaded {date}",
        description: "Date of the stored copy of the glossary.",
    },
    "glossary.none": {
        text: "The glossary hasn't been downloaded yet.",
        description: "Shown on the Glossary tab when no copy is stored.",
    },
    "glossary.failed": {
        text: "The last download failed ({date}). The stored copy is shown.",
        description: "Warning when the last download of the glossary failed; date is the attempt's time.",
    },
    "glossary.sheetsMissing": {
        text: "{count, plural, one {Sheet {missing} was not found in the table: its rows are} other {Sheets {missing} were not found in the table: their rows are}} not in the glossary. Sheets in the table: {found}. If a sheet was renamed, tell the developer its new name.",
        description: "Warning after a glossary download that did not find a sheet the site reads. {missing} and {found} are lists of sheet names, {count} how many are missing.",
    },
    "glossary.sheetName": {
        text: "“{name}”",
        description: "One sheet's name in a list of them, in quotes.",
    },
    "glossary.refresh": {
        text: "Refresh glossary",
        description: "Button that downloads the glossary again from the team's Google Sheet.",
    },
    "glossary.refreshing": {
        text: "Downloading…",
        description: "The refresh button while the download runs.",
    },
    "glossary.open": {
        text: "Open in the sheet",
        description: "Link to the team's Google Sheet, where the glossary is edited.",
    },
    "glossary.readOnly": {
        text: "Edits are made in the sheet only.",
        description: "Note beside the link to the sheet.",
    },
    "glossary.search": {
        text: "Search English or Russian",
        description: "Placeholder of the glossary search box.",
    },
    "glossary.searchLabel": {
        text: "Search the glossary",
        description: "Accessible name of the glossary search box.",
    },
    "glossary.clear": {
        text: "Clear search",
        description: "Button that empties the glossary search box.",
    },
    "glossary.sheet": {
        text: "Sheet",
        description: "Label of the sheet filter of the glossary, and its column.",
    },
    "glossary.sheetAll": {
        text: "All sheets",
        description: "Sheet filter option: every sheet.",
    },
    "glossary.sort": {
        text: "Sort",
        description: "Label of the glossary sort select.",
    },
    "glossary.sort.sheet": { text: "As in the sheet", description: "Sort option: sheet and row order." },
    "glossary.sort.en": { text: "English A–Z", description: "Sort option: by the English term." },
    "glossary.sort.ru": { text: "Russian А–Я", description: "Sort option: by the Russian term." },
    "glossary.sort.count": { text: "Most used in the story", description: "Sort option: by how many story lines hold the term." },
    "glossary.col.en": { text: "English", description: "Glossary column: the English term." },
    "glossary.col.ru": { text: "Russian", description: "Glossary column: how to translate it." },
    "glossary.col.notes": { text: "Notes", description: "Glossary column: the sheet's notes, synonyms and comment." },
    "glossary.col.count": { text: "In story", description: "Glossary column: how many story lines hold the term." },
    "glossary.plural": {
        text: "pl. {form}",
        description: "The Russian plural of a race or similar term; form is the plural.",
    },
    "glossary.summary": {
        text: "{shown, plural, one {# term} other {# terms}} of {total}",
        description: "Count above the glossary table.",
    },
    "glossary.empty": {
        text: "No terms match.",
        description: "Shown when the search and filter leave no terms.",
    },
    "glossary.tableLabel": {
        text: "Glossary",
        description: "Accessible name of the glossary table.",
    },
    "dev.title": {
        text: "Development sign-in",
        description: "Heading of the development sign-in page.",
    },
    "dev.button": {
        text: "Sign in as translator",
        description: "Button on the development sign-in page.",
    },
    "dev.off": {
        text: "Development sign-in is switched off on this backend.",
        description: "Shown on the development sign-in page when the backend does not allow it.",
    },
    "dev.failed": {
        text: "Couldn't sign in.",
        description: "Shown when the development sign-in request fails.",
    },
    "tabs.edits": {
        text: "Edits",
        description: "Tab of the translators' section: proposals (mine, or everyone's), decisions in the list, the export.",
    },
    "status.unchecked": {
        text: "Not checked",
        description: "Status of a story line nobody has proposed or decided anything for.",
    },
    "status.proposed": {
        text: "Has proposals",
        description: "Status of a story line with at least one translator's proposal; shown as a dot by the line number.",
    },
    "status.approved": {
        text: "Approved",
        description: "Status of a story line whose translation the lead approved.",
    },
    "status.outdated": {
        text: "Outdated",
        description: "Status of a decision made for an English text the story no longer has at that place (it changed in an import).",
    },
    "proposal.mine": {
        text: "My proposal",
        description: "Author label of the viewer's own proposal for a line.",
    },
    "proposal.edited": {
        text: "edited",
        description: "Marks a proposal that was rewritten after it was first saved.",
    },
    "proposal.from.translator": {
        text: "from {name}'s variant",
        description: "Marks a proposal that started from a translator's variant; {name} is the translator.",
    },
    "proposal.from.old": {
        text: "from the old pack",
        description: "Marks a proposal that started from the old pack's Russian.",
    },
    "proposal.from.ai": {
        text: "from machine translation",
        description: "Marks a proposal that started from the AI's translation.",
    },
    "proposal.from.kit": {
        text: "from the review kit",
        description: "Marks a proposal that came from the review kit's reports (reserved).",
    },
    "proposal.from.own": {
        text: "own text",
        description: "Marks a proposal written by the translator.",
    },
    "proposal.agreed": {
        text: "{count, plural, one {# agrees} other {# agree}}",
        description: "How many translators agree with a proposal.",
    },
    "proposal.edit": {
        text: "Edit",
        description: "Button under the viewer's own proposal in the story table: opens it in the editor.",
    },
    "proposal.rewrite": {
        text: "Rewrite",
        description: "Button in My edits: opens the proposal's text for rewriting.",
    },
    "proposal.delete": {
        text: "Delete",
        description: "Button deleting the viewer's own proposal.",
    },
    "edit.failedSave": {
        text: "Couldn't save the proposal.",
        description: "Toast when saving a proposal fails.",
    },
    "edit.failedDelete": {
        text: "Couldn't delete the proposal.",
        description: "Toast when deleting a proposal fails.",
    },
    "outdated.proposal": {
        text: "{name}'s proposal for the previous English",
        description: "Label of a proposal left at a line whose English has since changed; name is its author.",
    },
    "outdated.approval": {
        text: "Approved by {name} for the previous English",
        description: "Label of an approval left at a line whose English has since changed.",
    },
    "outdated.was": {
        text: "Was for: {en}",
        description: "The old English text an outdated decision was made for.",
    },
    "comment.failed": {
        text: "Couldn't save the comment.",
        description: "Toast when adding, resolving or deleting a comment fails.",
    },
    "comment.resolve": {
        text: "Resolved",
        description: "Button marking a comment as resolved (it then folds away).",
    },
    "comment.reopen": {
        text: "Reopen",
        description: "Button marking a resolved comment as open again.",
    },
    "comment.delete": {
        text: "Delete",
        description: "Button deleting the viewer's own comment.",
    },
    "comment.resolvedBy": {
        text: "resolved by {name}",
        description: "Marks a resolved comment; name is who resolved it.",
    },
    "comment.resolvedCount": {
        text: "{count, plural, one {# resolved comment} other {# resolved comments}}",
        description: "Button that unfolds the resolved comments of a line.",
    },
    "editor.label": {
        text: "My translation",
        description: "Label of the editor of the viewer's own proposal.",
    },
    "editor.label.translator": {
        text: "My translation, from {name}'s variant",
        description: "Label of the editor when it started from a translator's variant; {name} is the translator.",
    },
    "editor.label.old": {
        text: "My translation, from the old pack",
        description: "Label of the editor when it started from the old pack's Russian.",
    },
    "editor.label.ai": {
        text: "My translation, from machine translation",
        description: "Label of the editor when it started from the AI's translation.",
    },
    "editor.rewrite": {
        text: "Rewrite my proposal",
        description: "Label of the rewrite box in My edits.",
    },
    "editor.wholeEntry": {
        text: "All its lines are saved together.",
        description: "Under the editor of a multi-line story text.",
    },
    "editor.sameAsGame": {
        text: "This is the game's text as it is: there is nothing to propose.",
        description: "Under the editor when the text equals the game's current Russian (saving is off).",
    },
    "editor.save": {
        text: "Save",
        description: "Button saving the proposal.",
    },
    "editor.cancel": {
        text: "Cancel",
        description: "Button closing the editor without saving.",
    },
    "editor.keys": {
        text: "Ctrl+Enter saves, Esc cancels",
        description: "Keyboard hint under the editor.",
    },
    "spread.title": {
        text: "The same English is in {count, plural, one {# more place} other {# more places}}: replace it there too?",
        description: "Heading of the dialog after saving a proposal whose English stands in other places too.",
    },
    "spread.hint": {
        text: "Each place gets its own proposal; in Edits they are one edit. A place approved already starts unticked.",
        description: "Under the heading of the dialog «replace it there too».",
    },
    "spread.tick": {
        text: "Replace here too",
        description: "Accessible name of the tick box at one place in the dialog «replace it there too».",
    },
    "spread.approved": {
        text: "approved: {text}",
        description: "Under the game's text of a place in the dialog «replace it there too»: what is approved there.",
    },
    "spread.onlyHere": {
        text: "Only here",
        description: "Button closing the dialog «replace it there too» without proposing anywhere else.",
    },
    "spread.apply": {
        text: "Replace in {count, plural, one {# place} other {# places}}",
        description: "Button writing the proposal at the ticked places.",
    },
    "spread.done": {
        text: "Proposed in {count, plural, one {# more place} other {# more places}}",
        description: "Toast after the proposal was written at other places.",
    },
    "spread.failed": {
        text: "Could not write the proposals",
        description: "Error toast of the dialog «replace it there too».",
    },
    "shared.note": {
        text: "Shared entry: changes everywhere ({count, plural, one {# place} other {# places}})",
        description: "Under a text of a card, in the editor and in the list of places: one entry of the textmap many places show (a class, a base skill, a speaker's name), so an edit changes all of them.",
    },
    "places.show": {
        text: "Show places",
        description: "Button unfolding the list of the places of a line.",
    },
    "places.load": {
        text: "Couldn't load the places of this line.",
        description: "Load failure of the list of places of a line.",
    },
    "places.item": {
        text: "{group} › {story} · line {n}",
        description: "One place of a line: chapter › story · line number in the story table.",
    },
    "places.itemBare": {
        text: "{story} · line {n}",
        description: "One place of a line whose chapter is unknown.",
    },
    "places.here": {
        text: "this line",
        description: "Marks the current line in the list of its places.",
    },
    "places.more": {
        text: "and {count} more",
        description: "Under a cut list of places.",
    },
    "where.item": {
        text: "Story › {group} › {story} › line {n}",
        description: "Where a proposal was made, in My edits.",
    },
    "where.places": {
        text: "in {count} places",
        description: "Under the place in My edits: how many story lines hold the same entry.",
    },
    "history.open": {
        text: "History ({count})",
        description: "Button unfolding the texts a proposal has had; count is how many.",
    },
    "history.label": {
        text: "Texts of this proposal, newest first",
        description: "Accessible name of a proposal's history list.",
    },
    "history.current": {
        text: "current",
        description: "Marks the current text in a proposal's history.",
    },
    "history.load": {
        text: "Couldn't load the history.",
        description: "Load failure of a proposal's history.",
    },
    "state.proposed": {
        text: "Proposed",
        description: "State of a proposal in My edits: waiting for the lead.",
    },
    "state.approved": {
        text: "Approved",
        description: "State of a proposal the lead approved.",
    },
    "state.otherApproved": {
        text: "Another approved",
        description: "State of a proposal when the lead approved another variant for the line.",
    },
    "state.outdated": {
        text: "Outdated",
        description: "State of a proposal whose English is gone from the story since an import.",
    },
    "edits.all": {
        text: "Everyone's edits",
        description: "View menu of the Edits tab (translators): show every member's proposals, not only mine.",
    },
    "edits.load": {
        text: "Couldn't load the edits.",
        description: "Load failure of My edits.",
    },
    "edits.empty": {
        text: "No proposals yet",
        description: "Heading of the empty My edits tab.",
    },
    "edits.emptyHint": {
        text: "Open a story and press Propose on a line.",
        description: "Hint under the empty My edits heading.",
    },
    "edits.count": {
        text: "{count, plural, one {# proposal} other {# proposals}}",
        description: "Above the My edits table.",
    },
    "edits.tableLabel": {
        text: "Proposals",
        description: "Accessible name of the My edits table.",
    },
    "edits.col.was": {
        text: "Was (in the game)",
        description: "My edits column: the game's Russian now and its English.",
    },
    "edits.col.now": {
        text: "Now (proposed)",
        description: "My edits column: the proposal's text.",
    },
    "edits.col.where": {
        text: "Where",
        description: "My edits column: the place of the proposal.",
    },
    "edits.col.state": {
        text: "State",
        description: "My edits column: proposed, approved, outdated.",
    },
    "edits.col.date": {
        text: "Date",
        description: "My edits column: when the proposal was last saved.",
    },
    "nickname.fallback": {
        text: "Doctor",
        description: "Shown for {@nickname} in story text when the signed-in member has no game nickname.",
    },
    "glossary.translatorSheet": {
        text: "Glossary",
        description: "Name shown for the glossary sheet copied from a translator's own glossary; its terms are variants, not approved.",
    },
    "action.propose": {
        text: "Propose",
        description: "Button at the top right of a line's Russian (on hover): opens the editor for a proposed translation.",
    },
    "action.proposeThis": {
        text: "Propose, starting from this variant",
        description: "Icon button of a translator's or the machine's variant: open the editor with its text.",
    },
    "action.remark": {
        text: "Remark",
        description: "Button on a line: a remark (a question or a problem) that can later be marked resolved.",
    },
    "action.note": {
        text: "Note",
        description: "Button on a line: a translator's note (why it is translated so, a reference, a fact); never resolved.",
    },
    "proposal.by": {
        text: "{name}",
        description: "Author label over another translator's proposal; name is the author.",
    },
    "proposal.contextBadge": {
        text: "This place only",
        description: "Badge on a proposal made for one place of the line only (not for every place of the same English).",
    },
    "remark.label": {
        text: "Remark",
        description: "Label of a remark under a line.",
    },
    "remark.editorLabel": {
        text: "Remark on this line",
        description: "Label of the remark box.",
    },
    "remark.save": {
        text: "Add remark",
        description: "Button saving a remark.",
    },
    "note.label": {
        text: "Translator's note",
        description: "Label of a translator's note under a line or a variant.",
    },
    "note.editorLabel": {
        text: "Translator's note",
        description: "Label of the note box.",
    },
    "note.save": {
        text: "Add note",
        description: "Button saving a translator's note.",
    },
    "note.about": {
        text: "About",
        description: "Label of the select choosing what a note is about: the line or one variant.",
    },
    "note.aboutLine": {
        text: "The whole line",
        description: "Option: the note is about the line.",
    },
    "note.aboutGame": {
        text: "The Russian as in the game",
        description: "Option: the note is about the game's current translation.",
    },
    "note.aboutProposal": {
        text: "{name}'s proposal",
        description: "Option: the note is about a translator's proposal; name is its author.",
    },
    "note.aboutTranslator": {
        text: "{name}'s variant",
        description: "Option: the note is about a translator's variant; {name} is the translator.",
    },
    "note.aboutAi": {
        text: "Machine translation",
        description: "Option: the note is about the AI's translation.",
    },
    "note.forGone": {
        text: "About a variant that is no longer here: {text}",
        description: "Above a note whose variant was deleted or replaced; text is the variant as it was.",
    },
    "comment.quote": {
        text: "On: “{quote}”",
        description: "The fragment of the line a remark or note is about.",
    },
    "comment.quoteHint": {
        text: "Select a fragment first to comment on it.",
        description: "Hint in the remark or note box when no fragment is selected.",
    },
    "comment.dropQuote": {
        text: "Whole line",
        description: "Button removing the selected fragment from a new remark or note.",
    },
    "places.before": {
        text: "Before:",
        description: "Label of the line before, in the list of the places of a line.",
    },
    "places.after": {
        text: "After:",
        description: "Label of the line after, in the list of the places of a line.",
    },
    "save.title": {
        text: "This line stands in {count} places",
        description: "Heading of the dialog when saving a proposal for a line whose English appears in several places.",
    },
    "save.proposalOnly": {
        text: "This is a proposal: it reaches the game only once a translator approves it.",
        description: "Shown under the editor and in the save dialog.",
    },
    "editor.insertNickname": {
        text: "Insert the nickname",
        description: "Button under the editor: inserts the {@nickname} chip at the cursor.",
    },
    "translatorNotes.title": {
        text: "Translator's comments to the chapter ({count})",
        description: "Button unfolding a translator's footnotes to the chapter, above the story table.",
    },
    "translatorNotes.author": {
        text: "Translator's comment · {name}",
        description: "Label of one of a translator's footnotes to the chapter; {name} is the translator.",
    },
    "service.music": {
        text: "Music: {name}",
        description: "Stage command in words: music starts; name is the track key.",
    },
    "service.musicStop": {
        text: "Music stops",
        description: "Stage command in words.",
    },
    "service.sound": {
        text: "Sound: {name}",
        description: "Stage command in words: a sound plays; name is its key.",
    },
    "service.soundStop": {
        text: "Sound stops",
        description: "Stage command in words.",
    },
    "service.background": {
        text: "Background: {name}",
        description: "Stage command in words: the background changes; name is the image key.",
    },
    "service.backgroundClear": {
        text: "Background removed",
        description: "Stage command in words.",
    },
    "service.image": {
        text: "Picture: {name}",
        description: "Stage command in words: a full-screen picture shows.",
    },
    "service.imageClear": {
        text: "Picture removed",
        description: "Stage command in words.",
    },
    "service.onStage": {
        text: "On stage: {names}",
        description: "Stage command in words: who is shown; names are the characters.",
    },
    "service.stageClear": {
        text: "Stage empty",
        description: "Stage command in words: the characters leave.",
    },
    "service.fadeOut": {
        text: "Fade out",
        description: "Stage command in words: the screen darkens.",
    },
    "service.fadeIn": {
        text: "Fade in",
        description: "Stage command in words: the screen appears again.",
    },
    "service.shake": {
        text: "Camera shake",
        description: "Stage command in words.",
    },
    "service.cameraEffect": {
        text: "Camera effect",
        description: "Stage command in words.",
    },
    "service.pause": {
        text: "Pause",
        description: "Stage command in words.",
    },
    "service.branch": {
        text: "Branch: choice {options}",
        description: "Stage command in words: the following lines are shown after the given choice.",
    },
    "service.video": {
        text: "Video",
        description: "Stage command in words.",
    },
    "service.volume": {
        text: "Volume",
        description: "Stage command in words.",
    },
    "service.other": {
        text: "{name}",
        description: "Stage command the section does not describe: its name only.",
    },
    "glossary.col.game": {
        text: "As in the game",
        description: "Glossary column: the Russian words the game uses for the term, with the number of lines.",
    },
    "glossary.col.consistency": {
        text: "Consistency",
        description: "Glossary column: the share of the term's lines whose Russian holds the glossary's form.",
    },
    "glossary.col.cn": {
        text: "CN",
        description: "Glossary column: the term's Chinese.",
    },
    "glossary.consistencyHint": {
        text: "{found} of {checked} lines hold the glossary's form",
        description: "Tooltip of the consistency value.",
    },
    "glossary.cnFromGame": {
        text: "From the game's speaker names",
        description: "Tooltip of a Chinese name taken from the story's speakers.",
    },
    "glossary.variantGlossary": {
        text: "The glossary's form",
        description: "Marks the game's word that is the glossary's form.",
    },
    "glossary.sharedHint": {
        text: "Same English as “{key}”: the lines are counted there.",
        description: "Tooltip of the dash for a glossary entry spelled like another.",
    },
    "glossary.showLines": {
        text: "Show lines",
        description: "Button opening the story lines of a glossary term.",
    },
    "glossary.sort.consistency": {
        text: "Least consistent first",
        description: "Glossary sort option.",
    },
    "glossary.lines.title": {
        text: "Lines with “{term}”",
        description: "Heading of the dialog listing a term's story lines.",
    },
    "glossary.lines.description": {
        text: "Glossary: {ru}",
        description: "Line under the heading: the glossary's translation.",
    },
    "glossary.lines.missing": {
        text: "Only lines without the glossary's form",
        description: "Switch in the term lines dialog.",
    },
    "glossary.lines.count": {
        text: "{shown} of {total}",
        description: "How many lines are listed out of all.",
    },
    "glossary.lines.load": {
        text: "Couldn't load the lines.",
        description: "Load failure of a term's lines.",
    },
    "terms.verified": {
        text: "approved",
        description: "Mark beside a glossary term on a line approved after the term last changed: checked by the team, not marked.",
    },
    "terms.verifiedHint": {
        text: "The line is approved: counted as checked for this term.",
        description: "Tooltip of the 'approved' mark beside a glossary term.",
    },
    "terms.changedAfterApproval": {
        text: "the glossary changed after the approval",
        description: "Mark beside a glossary term whose form is missing on an approved line because the glossary changed the term after the approval.",
    },
    "glossary.error.offline": {
        text: "No connection to Google.",
        description: "Why the glossary download failed: the sheet's server could not be reached.",
    },
    "glossary.error.forbidden": {
        text: "The sheet is closed for viewing: it must be shared as “anyone with the link can view”.",
        description: "Why the glossary download failed: Google answered its sign-in page instead of the workbook.",
    },
    "glossary.error.changed": {
        text: "The sheet has changed: {what}.",
        description: "Why the glossary download failed; what is the backend's note (no known sheet, or a sheet without terms — the columns moved).",
    },
    "glossary.error.other": {
        text: "{message}",
        description: "Why the glossary download failed, as the backend put it.",
    },
    "glossary.variantOther": {
        text: "Not the glossary's form",
        description: "Marks a game's word (or phrase) that is not the glossary's form.",
    },
    "glossary.fix.button": {
        text: "Replace with the glossary's form",
        description: "Button beside a game variant that is not the glossary's form: opens the dialog that writes proposals with the form put in.",
    },
    "glossary.fix.title": {
        text: "“{from}” → “{to}”",
        description: "Heading of the replace dialog: the game's variant and the glossary's form.",
    },
    "glossary.fix.description": {
        text: "A proposal for every line below gets the glossary's form in the same case; the translators approve them as usual. A line whose case is not sure is left to you.",
        description: "Line under the replace dialog's heading.",
    },
    "glossary.fix.summary": {
        text: "{sure, plural, one {# line} other {# lines}} ready; {unsure} to check by hand",
        description: "Counts above the replace dialog's table.",
    },
    "glossary.fix.table": {
        text: "Lines to replace in",
        description: "Accessible name of the replace dialog's table.",
    },
    "glossary.fix.col.result": {
        text: "Will be",
        description: "Column of the replace dialog: the text with the glossary's form put in.",
    },
    "glossary.fix.byHand": {
        text: "check by hand: write what it becomes below",
        description: "Replace dialog: the case is not sure for this line; the box under it takes the new text (typing ticks the line).",
    },
    "glossary.fix.approved": {
        text: "approved",
        description: "In the replace dialog: the entry is approved already (the proposal will be a newer one).",
    },
    "glossary.fix.apply": {
        text: "Write {count, plural, one {# proposal} other {# proposals}}",
        description: "Button of the replace dialog that writes the proposals (one per entry).",
    },
    "glossary.fix.done": {
        text: "{count, plural, one {# proposal} other {# proposals}} written",
        description: "Toast after the replace dialog wrote the proposals.",
    },
    "glossary.fix.failed": {
        text: "Couldn't write the proposals.",
        description: "Toast when the replace dialog's request failed.",
    },
    "glossary.lines.empty": {
        text: "No lines.",
        description: "Shown when a term has no lines (or none without the form).",
    },
    "checks.recommended": {
        text: "recommended",
        description: "Badge on the one variant of a line that passes every check and wins by the rule (most agreed proposal, else a translator's, the machine's, the game's).",
    },
    "checks.recommendedHint": {
        text: "The best variant without errors.",
        description: "Tooltip of the recommended badge.",
    },
    "checks.glossaryHint": {
        text: "The glossary's form is missing: {terms}",
        description: "Tooltip of the missing glossary terms of a variant; terms are 'English → Russian' pairs.",
    },
    "checks.placeholdersHint": {
        text: "A substitution ({0}, nickname) differs from the English.",
        description: "Tooltip of the substitutions mark; the mark itself lists them.",
    },
    "checks.newlines": {
        text: "line breaks {ru} / {en}",
        description: "Short mark: the variant's line breaks differ from the English (variant's count / English's).",
    },
    "checks.newlinesHint": {
        text: "Line breaks: {ru} here, {en} in the English.",
        description: "Tooltip of the line-breaks mark.",
    },
    "checks.longer": {
        text: "+{share}",
        description: "Short mark: the variant is noticeably longer than the game's Russian; share is how much longer (a percentage).",
    },
    "checks.longerHint": {
        text: "Longer than in the game: may not fit the dialogue box.",
        description: "Tooltip of the length mark.",
    },
    "checks.address": {
        text: "“{form}”",
        description: "Short mark: the variant addresses with this form, unlike the speaker's neighbouring lines.",
    },
    "checks.addressHint": {
        text: "The speaker's neighbouring lines in this scene say “{form}”.",
        description: "Tooltip of the ты / вы mark; form is what the neighbouring lines use.",
    },
    "checks.gender": {
        text: "check the gender",
        description: "Short mark (to look at, not an error): the variant's gender may be wrong — «я сделал» from a woman, or the Chinese says 她 (she) where the Russian says «он».",
    },
    "checks.genderSpeakerHint": {
        text: "{want, select, f {The speaker is a woman (the game's file), the text speaks of her as of a man: «я сделал», «я рад».} other {The speaker is a man (the game's file), the text speaks of him as of a woman: «я сделала», «я рада».}} It may be wrong: check.",
        description: "Tooltip of «check the gender» by the speaker; want is f or m, the speaker's gender.",
    },
    "checks.genderCnHint": {
        text: "{want, select, f {The Chinese says 她 (she), the text only «он», «его»…} other {The Chinese says 他 (he), the text only «она», «её»…}} It may be wrong: check.",
        description: "Tooltip of «check the gender» by the Chinese pronoun; want is f or m.",
    },
    "mixed.others": {
        text: "and {count} more",
        description: "Search, under the speaker’s name of a line said by several operators: how many others.",
    },
    "checks.addressCn": {
        text: "“{form}” by the Chinese",
        description: "Short mark (to look at, not an error): the Chinese asks for this form of address (您 → вы).",
    },
    "checks.addressCnHint": {
        text: "The Chinese says {polite, select, yes {您 (polite): «вы» is expected} other {你 (one person, not polite): «ты» is expected}}. It may be wrong: check.",
        description: "Tooltip of the ты / вы mark by the Chinese; polite is yes when 您 asks for «вы», no when 你 asks for «ты».",
    },
    "service.guessed": {
        text: "{name} (presumably)",
        description: "A story sprite's name guessed from who talks after it appears (not an operator).",
    },
    "agree.label": {
        text: "Agree",
        description: "Accessible name of the agree button of a variant (a thumbs-up with the count).",
    },
    "agree.hint": {
        text: "Agree with this variant",
        description: "Tooltip of the agree button when nobody has agreed yet.",
    },
    "agree.who": {
        text: "{count, plural, one {# agrees} other {# agree}}: {names}",
        description: "Tooltip of the agree button: how many and who.",
    },
    "read.button": {
        text: "I have read this scene",
        description: "Toggle above the story table: the member marks the story read.",
    },
    "read.by": {
        text: "Read: {names}",
        description: "Who has read the story, with dates; names is a comma-separated list.",
    },
    "read.item": {
        text: "{name} ({date})",
        description: "One reader of the story and when.",
    },
    "read.failed": {
        text: "Couldn't save the mark.",
        description: "Toast when marking a story read fails.",
    },
    "progress.label": {
        text: "Progress of the story",
        description: "Accessible name of the story's progress meter.",
    },
    "progress.summary": {
        text: "Checked {checked} · waiting {waiting} · outdated {outdated}",
        description: "Story progress above the table; checked is a percentage, waiting and outdated are line counts.",
    },
    "progress.short": {
        text: "{checked} checked · {waiting} waiting · {outdated} outdated",
        description: "Short progress under a chapter or story name in the pickers.",
    },
    "agree.failed": {
        text: "Couldn't save your vote.",
        description: "Toast when agreeing with a variant (or taking it back) fails.",
    },
    "approve.button": {
        text: "Approve",
        description: "The lead's button on a variant: approve it for the game (the game's Russian: checked, kept).",
    },
    "approve.withdraw": {
        text: "Withdraw approval",
        description: "The lead's button on the approved variant.",
    },
    "approve.failed": {
        text: "Couldn't save the approval.",
        description: "Toast when approving or withdrawing fails.",
    },
    "approved.here": {
        text: "approved for this place",
        description: "Badge on a one-place proposal the lead approved.",
    },
    "filter.label": {
        text: "Status",
        description: "Label of the status filter above a table (lines with proposals, with a recommendation, with errors…).",
    },
    "filter.all": {
        text: "All lines",
        description: "Filter option: every line.",
    },
    "filter.proposals": {
        text: "With proposals",
        description: "Filter option: lines with translators' proposals.",
    },
    "filter.recommended": {
        text: "With a recommendation",
        description: "Filter option: lines where a variant is recommended (the game's text has a mark).",
    },
    "filter.outdated": {
        text: "Outdated",
        description: "Filter option: lines with a decision left for a previous English.",
    },
    "filter.remarks": {
        text: "With open remarks",
        description: "Filter option: lines with remarks not yet resolved.",
    },
    "filter.count": {
        text: "{shown} of {total}",
        description: "How many lines the filter shows.",
    },
    "bulk.recommended": {
        text: "Approve the recommended in the whole scene…",
        description: "The lead's button above the table: opens the list of recommended variants to approve.",
    },
    "bulk.game": {
        text: "Whole scene as in the game, checked…",
        description: "The lead's button above the table: marks the game's Russian of the scene's lines checked.",
    },
    "bulk.recommendedTitle": {
        text: "Approve {count, plural, one {# recommended variant} other {# recommended variants}}",
        description: "Heading of the dialog approving a scene's recommended variants.",
    },
    "bulk.recommendedHint": {
        text: "Untick the lines to leave out.",
        description: "Text of the dialog approving recommended variants.",
    },
    "bulk.gameTitle": {
        text: "Mark the game's Russian checked in {count, plural, one {# line} other {# lines}}",
        description: "Heading of the dialog marking a scene as in the game.",
    },
    "bulk.gameHint": {
        text: "The game's text stays; approved lines are not changed.",
        description: "Text of the dialog marking a scene as in the game.",
    },
    "bulk.gameSkipped": {
        text: "Left out: {proposals} with proposals, {marks} with a mark on the game's text.",
        description: "In the as-in-the-game dialog: how many lines are left out by default.",
    },
    "bulk.gameInclude": {
        text: "Include them too",
        description: "Checkbox in the as-in-the-game dialog: also mark the left-out lines checked.",
    },
    "bulk.confirm": {
        text: "Approve",
        description: "Button confirming a batch approval.",
    },
    "bulk.done": {
        text: "Approved: {approved}, skipped: {skipped}.",
        description: "Toast after a batch approval.",
    },
    "bulk.failed": {
        text: "Couldn't approve the scene.",
        description: "Toast when a batch approval fails.",
    },
    "export.open": {
        text: "Export\u2026",
        description: "Button in My edits opening the export of the textmap.",
    },
    "export.title": {
        text: "Export the textmap",
        description: "Heading of the export dialog: the export is Kolooo's textmap JSON with the decided translations put in.",
    },
    "export.mode": {
        text: "What",
        description: "Label of the export mode choice.",
    },
    "export.mode.approved": {
        text: "Approved — for the game",
        description: "Export mode: the lead's approvals (the lead only).",
    },
    "export.mode.approvedHint": {
        text: "Only translators and admins export this.",
        description: "Hint under the approved mode for other members.",
    },
    "export.mode.review": {
        text: "All proposals — for checking (REVIEW)",
        description: "Export mode: every proposal not approved, marked REVIEW, not for the game.",
    },
    "export.run": {
        text: "Prepare",
        description: "Button preparing the export.",
    },
    "export.load": {
        text: "Couldn't prepare the export.",
        description: "Load failure of the export.",
    },
    "export.written": {
        text: "Entries changed in the textmap: {count}",
        description: "Export report: entries whose translation the export changed.",
    },
    "export.files": {
        text: "Files",
        description: "Heading of the list of exported files.",
    },
    "export.download": {
        text: "Download",
        description: "Link downloading one exported file.",
    },
    "export.howTo": {
        text: "Give the archive to the pack's maintainer: textmap.json is the textmap with our translations, report.txt lists every change. To check: upload textmap.json on the Admin tab and run the import \u2014 nothing on the site should change, the approved text becomes the game's.",
        description: "Hint in the export dialog: what to do with the archive and how to check it. Keep \u00abAdmin\u00bb as the tab is called.",
    },
    "release.in": {
        text: "went out in pack {version}",
        description: "Badge on an approved variant whose text went out in a pack version.",
    },
    "release.title": {
        text: "Went out in a pack",
        description: "Heading of the pack maintainer's block in the export dialog.",
    },
    "release.hint": {
        text: "Mark it once the pack from this export is out.",
        description: "Text of the pack maintainer's block.",
    },
    "release.version": {
        text: "Pack version",
        description: "Label of the pack version field.",
    },
    "release.note": {
        text: "Note",
        description: "Label of the optional note of a pack release.",
    },
    "release.mark": {
        text: "Mark as gone out",
        description: "Button marking the approved entries as gone out in the pack version.",
    },
    "release.done": {
        text: "Marked in {version}: {count} entries.",
        description: "After marking a release: how many approved entries were marked as gone out.",
    },
    "release.last": {
        text: "Last: {version} ({date}, {by})",
        description: "The last pack version marked.",
    },
    "release.failed": {
        text: "Couldn't mark the release.",
        description: "Toast when marking a pack release fails.",
    },
    "export.same": {
        text: "Already as in the textmap (not changed): {count}",
        description: "Export report: decided places whose text the textmap holds already (approvals \u00abas in the game\u00bb too).",
    },
    "export.missing": {
        text: "Not exported \u2014 the textmap has no such place: {count} (listed in report.txt)",
        description: "Export report: decided places with no textmap entry (choices, stickers, stories the textmap lacks), so not written.",
    },
    "export.alternatives": {
        text: "Places with several proposals (the most agreed taken): {count}",
        description: "Export report, review mode: places with more than one proposal.",
    },
    "export.file": {
        text: "{name} \u00b7 {size} MB \u00b7 built in {seconds} s",
        description: "Export report: the JSON written, its size in megabytes and how long the build took.",
    },
    "export.unchanged": {
        text: "Nothing changed: the file is byte for byte the uploaded textmap ({source}).",
        description: "Export report when the export equals the uploaded textmap (same sha256).",
    },
    "export.inArchive": {
        text: "in the archive",
        description: "Instead of a download link beside the textmap JSON in the export's file list: it downloads with the archive only (hundreds of MB).",
    },
    "export.archive": {
        text: "Download the archive {name}",
        description: "Button downloading the whole export as a ZIP; name is the archive's file name.",
    },
    "toggle.diff": {
        text: "Compare",
        description: "Switch above the story table: show each proposal as its changes against the text one step back.",
    },
    "toggle.diffHint": {
        text: "Added in green, removed in red.",
        description: "Hint under the Compare switch. One short line.",
    },
    "diff.vsGame": {
        text: "against the game's text",
        description: "Small note in a proposal's label line while Compare is on: its changes are shown against the Russian the game shows now.",
    },
    "diff.vsPrevious": {
        text: "against its previous version",
        description: "Small note in a proposal's label line while Compare is on: the proposal was rewritten, and its changes are shown against its previous text.",
    },
    "diff.gameChanged": {
        text: "The game's text changed on {date}",
        description: "Label over the comparison of the game's Russian with what it was before the last pack update (import). date is a formatted date.",
    },
    "diff.added": {
        text: "added",
        description: "Screen-reader word before a fragment the new version added.",
    },
    "diff.removed": {
        text: "removed",
        description: "Screen-reader word before a fragment the new version dropped.",
    },
    "action.history": {
        text: "History",
        description: "Button on a story line: opens the history of the line's translation.",
    },
    "lineHistory.title": {
        text: "History of the translation",
        description: "Title of the dialog with the history of one line's translation.",
    },
    "lineHistory.legend": {
        text: "Each text is compared with the one before it: added in green, removed in red.",
        description: "Explanation under the title of the line history dialog.",
    },
    "lineHistory.label": {
        text: "Changes, newest first",
        description: "Accessible name of the list in the line history dialog.",
    },
    "lineHistory.now": {
        text: "In the game now",
        description: "Label of the first row of the line history: the Russian the game shows now.",
    },
    "lineHistory.empty": {
        text: "Nothing has changed here yet.",
        description: "Shown in the line history dialog when the line has no proposals, decisions or pack changes.",
    },
    "lineHistory.game": {
        text: "The game's text changed (pack update)",
        description: "Line history entry: an import brought a new Russian from the pack.",
    },
    "lineHistory.proposed": {
        text: "{name} proposed",
        description: "Line history entry: a translator wrote a proposal. name is their nickname.",
    },
    "lineHistory.rewrote": {
        text: "{name} rewrote the proposal",
        description: "Line history entry: a translator rewrote their proposal. name is their nickname.",
    },
    "lineHistory.approved": {
        text: "{name} approved",
        description: "Line history entry: the lead approved this text. name is their nickname.",
    },
    "lineHistory.approvedGame": {
        text: "{name} checked the game's text and kept it",
        description: "Line history entry: the lead approved the game's Russian as it is. name is their nickname.",
    },
    "lineHistory.withdrew": {
        text: "{name} withdrew the approval",
        description: "Line history entry: the lead took an approval back. name is their nickname.",
    },
    "lineHistory.deleted": {
        text: "deleted",
        description: "Small mark in the line history: this proposal was deleted since.",
    },
    "rule.label": {
        text: '"Recommended" rule',
        description: "Label of the lead's select above the story table: which rule puts the recommended star on a line's variant.",
    },
    "rule.B": {
        text: "B — only where the game's text has a mark",
        description: "Option of the recommended rule: a star only on lines whose game text fails a check. The default.",
    },
    "rule.A": {
        text: "A — the best variant of every line",
        description: "Option of the recommended rule: a star on the best passing variant of every line.",
    },
    "rule.hint": {
        text: "One rule for the whole team.",
        description: "Hint next to the recommended rule select. One short line.",
    },
    "rule.failed": {
        text: "Couldn't change the rule.",
        description: "Toast when saving the recommended rule failed.",
    },
    "tabs.search": {
        text: "Search",
        description: "Tab of the translators' section: search every text of the game and edit it in the results.",
    },
    "search.label": {
        text: "Search every text",
        description: "Search tab of the translators' section: accessible name of the search box.",
    },
    "search.placeholder": {
        text: "English or Russian…",
        description: "Search tab of the translators' section: placeholder of the search box (it searches both).",
    },
    "search.clear": {
        text: "Clear",
        description: "Search tab of the translators' section: button that clears the search box.",
    },
    "search.whole": {
        text: "Whole word",
        description: "Search tab of the translators' section: checkbox, match whole words only.",
    },
    "search.section": {
        text: "Section",
        description: "Search tab of the translators' section: label of the section select.",
    },
    "search.status": {
        text: "State",
        description: "Search tab of the translators' section: label of the state select.",
    },
    "search.section.all": {
        text: "All",
        description: "Search tab of the translators' section: section select, every section.",
    },
    "search.section.story": {
        text: "Story",
        description: "Search tab of the translators' section: section select.",
    },
    "search.section.operators": {
        text: "Operators",
        description: "Search tab of the translators' section: section select.",
    },
    "search.section.enemies": {
        text: "Enemies",
        description: "Search tab of the translators' section: section select.",
    },
    "search.section.stages": {
        text: "Stages",
        description: "Search tab of the translators' section: section select.",
    },
    "search.section.items": {
        text: "Items",
        description: "Search tab of the translators' section: section select.",
    },
    "search.section.archives": {
        text: "Archives",
        description: "Search tab of the translators' section: section select (operator files, voice lines, outfit and module stories).",
    },
    "search.section.other": {
        text: "Interface and other",
        description: "Search tab of the translators' section: section select, the rest of the game's texts.",
    },
    "search.status.all": {
        text: "All",
        description: "Search tab of the translators' section: state select, any state.",
    },
    "search.status.unchecked": {
        text: "Not checked",
        description: "Search tab of the translators' section: state select, nobody proposed or approved anything.",
    },
    "search.status.proposed": {
        text: "Has proposals",
        description: "Search tab of the translators' section: state select.",
    },
    "search.status.approved": {
        text: "Approved",
        description: "Search tab of the translators' section: state select.",
    },
    "search.status.untranslated": {
        text: "Not translated",
        description: "Search tab of the translators' section: state select, the game shows no Russian.",
    },
    "search.found": {
        text: "Found: {count} · {millis} ms",
        description: "Search tab of the translators' section: how many texts match and how long the search took; count and millis come formatted.",
    },
    "search.prompt": {
        text: "Type a word, or choose a section or a state.",
        description: "Search tab of the translators' section: shown before anything is asked.",
    },
    "search.none": {
        text: "Nothing found.",
        description: "Search tab of the translators' section: no text matches.",
    },
    "search.more": {
        text: "Show more",
        description: "Search tab of the translators' section: button under the results that loads the next 50.",
    },
    "search.shown": {
        text: "Shown {shown} of {total}",
        description: "Search tab of the translators' section: next to Show more; numbers come formatted.",
    },
    "search.load": {
        text: "Couldn't search.",
        description: "Search tab of the translators' section: the search failed.",
    },
    "search.table": {
        text: "Found texts",
        description: "Search tab of the translators' section: accessible name of the results table.",
    },
    "search.where": {
        text: "Where",
        description: "Search tab of the translators' section: column header, where the text stands in the game.",
    },
    "search.alsoIn": {
        text: "{count} more",
        description: "Search tab of the translators' section: a button under the first place of a found text saying how many more places hold the same text; a click unfolds the list.",
    },
    "where.text": {
        text: "Game text · open in Search",
        description: "My edits: where a proposal for a text outside the story was made; links to the Search tab.",
    },
    "at.story": {
        text: "Story",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.operators": {
        text: "Operator",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.enemies": {
        text: "Enemy",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.stages": {
        text: "Stage",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.items": {
        text: "Item",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.archives": {
        text: "Archives",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.other": {
        text: "Interface and other",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the section, singular.",
    },
    "at.part.talent": {
        text: "Talent",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.skill": {
        text: "Skill",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.module": {
        text: "Module",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.base": {
        text: "Base skill",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.skin": {
        text: "Outfit",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.file": {
        text: "File",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.voice": {
        text: "Voice line",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.part.zone": {
        text: "Zone",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: which object part; a number may follow.",
    },
    "at.field.name": {
        text: "name",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.appellation": {
        text: "appellation",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.subclass": {
        text: "branch",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.tag": {
        text: "tag",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.trait": {
        text: "trait",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.description": {
        text: "description",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.potential": {
        text: "potential",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.mission": {
        text: "mission",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.effect": {
        text: "effect",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.story": {
        text: "story",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.group": {
        text: "series",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.usage": {
        text: "usage",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.dialog": {
        text: "quote",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.title": {
        text: "title",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.text": {
        text: "text",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.ability": {
        text: "ability",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.obtain": {
        text: "how to get",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.first": {
        text: "name, part 1",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.second": {
        text: "name, part 2",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.third": {
        text: "name, part 3",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.field.locked": {
        text: "when locked",
        description: "One part of where a text stands in the game data, as in «Operator › Amiya › Skill 2 › description»: the field, lower case.",
    },
    "at.table.rogue": {
        text: "Integrated Strategies",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.events": {
        text: "Events",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.base": {
        text: "Base",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.medals": {
        text: "Medals",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.sandbox": {
        text: "Reclamation Algorithm",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.ui": {
        text: "Interface labels",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.stages": {
        text: "Stages (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.files": {
        text: "Operator files (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.operators": {
        text: "Operators (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.voice": {
        text: "Operator voice lines (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.display": {
        text: "Profile decorations",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.review": {
        text: "Story archive",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.shop": {
        text: "Store",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.missions": {
        text: "Missions",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.gacha": {
        text: "Headhunting",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.tower": {
        text: "Stationary Security Service",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.skins": {
        text: "Outfits (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.charms": {
        text: "Charms",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.audio": {
        text: "Music",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.crisis": {
        text: "Contingency Contract",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.tips": {
        text: "Loading tips",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.modules": {
        text: "Modules (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.enemies": {
        text: "Enemies (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.teams": {
        text: "Factions",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.skills": {
        text: "Skills (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.clues": {
        text: "Clues",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.campaign": {
        text: "Annihilation",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.table.items": {
        text: "Items (other)",
        description: "A group of the game's tables in «Interface and other» of the translators' search: where a found text stands, in words.",
    },
    "at.file.unlinked": {
        text: "Not tied",
        description: "Where a dictionary entry tied to no place of the game data stands, in words («Interface and other › Not tied»); the dictionary's file name shows on hover.",
    },
    "at.field.levelUnknown": {
        text: "level not known",
        description: "A dictionary entry with a skill level's numbers put in, when no level's numbers fit it: «Skill 1 · level not known».",
    },
    "sections.levelPreview": {
        text: "How it reads at each level ({count})",
        description: "Fold under a skill's description on the operator's card: the description's Russian with each level's numbers put in, shown only (a level is no place of its own).",
    },
    "sections.levelFrom.approved": { text: "approved text", description: "Under a level's name: its Russian is the description's approved text." },
    "sections.levelFrom.proposal": { text: "proposal", description: "Under a level's name: its Russian is the description's most agreed proposal." },
    "sections.levelFrom.game": { text: "in the game", description: "Under a level's name: its Russian is the game's text of the description." },
    "sections.levelFrom.old": { text: "old pack", description: "Under a level's name: its Russian is the old pack's text of the description." },
    "sections.levels": {
        text: "{count, plural, one {# entry} other {# entries}} with the levels' numbers",
        description: "Fold under a skill's description on the operator's card: the dictionary entries with each level's numbers put in.",
    },
    "levels.hint": {
        text: "The dictionary has {count, plural, one {# entry} other {# entries}} of this skill with the levels' numbers put in: save, then “Apply to the levels”.",
        description: "Under the editor of a skill's description template, and the tooltip of the Apply to the levels button.",
    },
    "levels.apply": {
        text: "Apply to the levels ({count})",
        description: "Button beside my proposal for a skill's description template: writes my proposals for the level entries with each level's numbers put in.",
    },
    "levels.done": {
        text: "Proposals for the levels: {created} written, {skipped} skipped",
        description: "Toast after Apply to the levels; skipped are entries whose numbers do not fit the template or whose text would be the game's Russian.",
    },
    "levels.failed": {
        text: "Couldn't apply to the levels.",
        description: "Toast when Apply to the levels failed.",
    },
    "at.file.plugin": {
        text: "Plugin catalog",
        description: "Where a found text tied to no place of the game data is kept, in words (translators' search); the file name shows on hover.",
    },
    "search.fewer": {
        text: "Collapse",
        description: "Button that folds the list of a found text's places back to the first one (translators' search).",
    },
    "tabs.sections": {
        text: "Game sections",
        description: "Tab of the translators' section: the game's texts by section (operators, enemies, stages, items, interface), an object at a time.",
    },
    "sections.section": {
        text: "Section",
        description: "Label of the picker of a game section (operators, enemies, stages, items, interface and other) on the Game sections tab.",
    },
    "sections.object": {
        text: "Object",
        description: "Label of the picker of one object of the chosen game section (an operator, an enemy, a stage, an item).",
    },
    "sections.objectPlaceholder": {
        text: "Search: {count, plural, one {# object} other {# objects}}",
        description: "Placeholder of the object picker on the Game sections tab; it searches the Russian and English names.",
    },
    "sections.objectEmpty": {
        text: "No such objects.",
        description: "Shown in the object picker of the Game sections tab when nothing matches the typed name.",
    },
    "sections.choose": {
        text: "Choose an object.",
        description: "Shown on the Game sections tab until an object is chosen.",
    },
    "sections.load.objects": {
        text: "Couldn't load the section's objects.",
        description: "Load failure of the object list on the Game sections tab.",
    },
    "sections.load.lines": {
        text: "Couldn't load the object's texts.",
        description: "Load failure of one object's texts on the Game sections tab.",
    },
    "sections.table": {
        text: "Texts: {object}",
        description: "Accessible name of the table of one game object's texts.",
    },
    "sections.field": {
        text: "Field",
        description: "Column header of the table of a game object's texts: what of the object the text is (name, skill 2 description…).",
    },
    "sections.code": {
        text: "Code",
        description: "Row of a stage's card on the Game sections tab: the stage's code (0-1), which is shown and never translated.",
    },
    "sections.kind.token": {
        text: "summon",
        description: "Under an object's name in the operator picker of the Game sections tab: the object is a summoned unit, not an operator.",
    },
    "sections.kind.trap": {
        text: "device",
        description: "Under an object's name in the operator picker of the Game sections tab: the object is a deployable device or a stage element, not an operator.",
    },
    "sections.progress": {
        text: "{checked} checked · {waiting} waiting",
        description: "Short progress of one game object in its picker: the share of its texts approved and how many wait for a decision.",
    },
    "sections.summary": {
        text: "{count, plural, one {# text} other {# texts}}, {ru} with Russian",
        description: "Above the table of a game object's texts: how many texts it has and how many of them have Russian in the game.",
    },
    "sections.progressLong": {
        text: "Checked {checked} · waiting for a decision {waiting}",
        description: "Next to the progress bar above a game object's texts.",
    },
    "sections.progressLabel": {
        text: "Progress of the object",
        description: "Accessible name of the progress bar above a game object's texts.",
    },
    "at.field.class": {
        text: "class",
        description: "What of an operator a text is, in the list of a text's places: the operator's class (Guard, Caster…).",
    },
    "at.field.who": {
        text: "name",
        description: "What of an operator or an enemy a text is, in the list of a text's places and in the object's card: its name (an item or a stage has a «title» instead).",
    },
    "editor.insertToken": {
        text: "Insert {token}",
        description: "Tooltip of a button under the editor that inserts one substitution of the English original ({0}, {atk:0%}) at the cursor.",
    },
    "editor.removeToken": {
        text: "Remove",
        description: "Accessible name of the small cross on a substitution chip in the editor: removes the chip.",
    },
    "at.note.elite": {
        text: "Elite {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the operator's elite phase it comes at ({n} is 0, 1 or 2).",
    },
    "at.note.level": {
        text: "Lv. {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the operator's level it comes at.",
    },
    "at.note.potential": {
        text: "potential {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the potential it needs ({n} is 2 to 6).",
    },
    "at.note.skillLevel": {
        text: "skill level {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the skill's level, or a range of levels (1–7).",
    },
    "at.note.mastery": {
        text: "mastery {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the skill's mastery level, or a range (1–3).",
    },
    "at.note.moduleStage": {
        text: "module stage {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the module's stage, or a range (1–3).",
    },
    "at.note.number": {
        text: "No. {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: its number in a list (the second mission of a module, the third tag).",
    },
    "at.note.challenge": {
        text: "Challenge Mode",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the stage's challenge mode.",
    },
    "at.note.easy": {
        text: "Story Environment",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the stage in the story environment of a later main chapter.",
    },
    "at.note.normal": {
        text: "Standard Environment",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the stage in the standard environment of a later main chapter.",
    },
    "at.note.tough": {
        text: "Adverse Environment",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: the stage in the adverse environment of a later main chapter.",
    },
    "sections.same": {
        text: "{count, plural, one {# record} other {# identical records}} of the game",
        description: "Under an object's name in the picker of the Game sections tab: the game data keeps several records with this name and the very same texts; they are one card.",
    },
    "at.part.record": {
        text: "Operator record",
        description: "A part of an operator's archives in a place («Operator record 1 › description»): one of the operator's records (short personal stories unlocked with trust).",
    },
    "at.note.voiceSet": {
        text: "voice set {n}",
        description: "Part of the small line under a card's field name telling one text from the others at the same field: which set of voice lines it belongs to (the operator's own is 1; another form's or a dialect's follow).",
    },
    "long.show": {
        text: "Show all",
        description: "Small button in a table row whose text is long and folded to a few lines: unfolds the whole row.",
    },
    "long.hide": {
        text: "Fold",
        description: "Small button in a table row whose long text is unfolded: folds it back to a few lines.",
    },
    "sections.readStory": {
        text: "Read in Story",
        description: "Link under an operator record's introduction in the archives card: opens the record's story in the Story tab.",
    },
    "search.objects": {
        text: "Objects of the game named so",
        description: "Accessible name of the short list above the search results: the operators, enemies, items and stages whose name matches the query.",
    },
    "search.openCard": {
        text: "Open the card",
        description: "Link beside an object above the search results: opens the object's card on the Game sections tab.",
    },
    "selection.label": {
        text: "Selected text",
        description: "Accessible name of the small menu that appears at a word or phrase selected in a table of the translators' section.",
    },
    "selection.find": {
        text: "Find everywhere",
        description: "Button of the selected text's menu: opens the Search tab on the selected word or phrase.",
    },
    "selection.glossary": {
        text: "Find in the glossary",
        description: "Button of the selected text's menu: opens the Glossary tab filtered by the selected word.",
    },
    "selection.suggest": {
        text: "Suggest for the glossary",
        description: "Button of the selected text's menu: opens the dialog that sends the selected term to the lead as a suggestion for the glossary.",
    },
    "suggest.title": {
        text: "Suggest for the glossary",
        description: "Title of the dialog that suggests a term for the team's glossary.",
    },
    "suggest.description": {
        text: "The lead will see it in the Glossary tab. The team's sheet is not changed from here.",
        description: "Line under the title of the suggest-for-the-glossary dialog.",
    },
    "suggest.en": {
        text: "English",
        description: "Label of the English term field in the suggest-for-the-glossary dialog.",
    },
    "suggest.ru": {
        text: "Russian",
        description: "Label of the Russian translation field in the suggest-for-the-glossary dialog.",
    },
    "suggest.note": {
        text: "Note (optional)",
        description: "Label of the free-text note in the suggest-for-the-glossary dialog.",
    },
    "suggest.from": {
        text: "Noticed in: {en}",
        description: "Small line in the suggest dialog: the English of the line the term was selected in.",
    },
    "suggest.send": {
        text: "Send",
        description: "Button that sends a glossary suggestion to the lead.",
    },
    "suggest.sent": {
        text: "Sent to the translators.",
        description: "Toast after a glossary suggestion was saved.",
    },
    "suggest.failed": {
        text: "Couldn't save the suggestion.",
        description: "Toast when saving, deciding or deleting a glossary suggestion failed.",
    },
    "suggest.list": {
        text: "Suggested for the glossary: {count} · waiting {waiting}",
        description: "Button on the Glossary tab unfolding the list of terms members suggested; {waiting} of them have no decision yet.",
    },
    "suggest.listHint": {
        text: "A translator decides; an accepted term is added to the sheet by hand.",
        description: "Line above the list of suggested glossary terms.",
    },
    "suggest.status.open": {
        text: "waiting",
        description: "Badge on a suggested glossary term: no decision yet.",
    },
    "suggest.status.accepted": {
        text: "accepted",
        description: "Badge on a suggested glossary term: the lead accepted it.",
    },
    "suggest.status.declined": {
        text: "declined",
        description: "Badge on a suggested glossary term: the lead declined it.",
    },
    "suggest.by": {
        text: "{name}, {date}",
        description: "Who suggested a glossary term and when.",
    },
    "suggest.decidedBy": {
        text: "decided by {name}",
        description: "Who decided on a suggested glossary term.",
    },
    "suggest.accept": {
        text: "Accept",
        description: "The lead's button on a suggested glossary term.",
    },
    "suggest.decline": {
        text: "Decline",
        description: "The lead's button on a suggested glossary term.",
    },
    "suggest.reopen": {
        text: "Reopen",
        description: "The lead's button on a decided glossary suggestion: back to waiting.",
    },
    "suggest.delete": {
        text: "Delete",
        description: "Button deleting a glossary suggestion (its author or the lead).",
    },
    "tag.term": {
        text: "{name}",
        description: "A game term tag in words (the term's name as the game shows it, e.g. Stun), on a button of the editor and in a tooltip.",
    },
    "tag.termCode": {
        text: "term {code}",
        description: "A game term tag whose name is not known: by its code.",
    },
    "tag.style.vup": {
        text: "value raised",
        description: "A game style tag in words: marks a number that goes up (blue in the game).",
    },
    "tag.style.vdown": {
        text: "value lowered",
        description: "A game style tag in words: marks a number that goes down (red in the game).",
    },
    "tag.style.rem": {
        text: "remark",
        description: "A game style tag in words: a side remark in a description (orange in the game).",
    },
    "tag.style.kw": {
        text: "keyword",
        description: "A game style tag in words: a keyword.",
    },
    "tag.style.talpu": {
        text: "potential bonus",
        description: "A game style tag in words: the part of a talent a potential adds.",
    },
    "tag.style.item": {
        text: "stage object",
        description: "A game style tag in words: the name of a stage's object or device.",
    },
    "tag.style.condition": {
        text: "stage condition",
        description: "A game style tag in words: the heading of a stage's special conditions.",
    },
    "tag.style.get": {
        text: "gained",
        description: "A game style tag in words: something gained.",
    },
    "tag.style.lose": {
        text: "lost",
        description: "A game style tag in words: something lost.",
    },
    "tag.style.other": {
        text: "highlight {code}",
        description: "A game style tag with no name of its own: by its code.",
    },
    "tag.inline.i": {
        text: "italic",
        description: "Unity's <i> tag in words.",
    },
    "tag.inline.b": {
        text: "bold",
        description: "Unity's <b> tag in words.",
    },
    "tag.inline.u": {
        text: "underlined",
        description: "Unity's <u> tag in words.",
    },
    "tag.color": {
        text: "colour {color}",
        description: "Unity's <color=…> tag in words.",
    },
    "tag.size": {
        text: "size",
        description: "Unity's <size=…> tag in words.",
    },
    "tag.paragraph": {
        text: "paragraph",
        description: "A story's paragraph span in words.",
    },
    "tag.token.nickname": {
        text: "the player's nickname",
        description: "The {@nickname} substitution in words.",
    },
    "tag.token.value": {
        text: "value {name}",
        description: "A substitution the game fills in, in words.",
    },
    "editor.wrap": {
        text: "Wrap the selected text: {tag}",
        description: "Tooltip of a tag's button under the editor.",
    },
    "editor.unwrap": {
        text: "Remove the tag: {tag}",
        description: "Button under the editor while the cursor is inside a wrapped span: removes both halves of the tag, the text stays.",
    },
    "editor.wrapHint": {
        text: "Select a word and press a tag.",
        description: "Hint beside the tags' buttons under the editor.",
    },
    "editor.tagsDiffer": {
        text: "The tags are not the original's.",
        description: "Warning under the editor when the translation's markup tags differ from the English's.",
    },
    "editor.tagsMissing": {
        text: "Missing: {tags}.",
        description: "Part of the tags warning under the editor: tags of the English the translation lacks.",
    },
    "editor.tagsExtra": {
        text: "Tags the original lacks: {tags}.",
        description: "Warning under the editor (warning colour): tags the English does not have.",
    },
    "proposal.onlyHere": {
        text: "only here — needs the pack maintainer's decision",
        description: "Prominent badge on a proposal made for one place of the game data outside the story: the game shows one translation for an English text everywhere, so only the pack's maintainer can make this place differ.",
    },
    "tabs.admin": {
        text: "Admin",
        description: "Tab of the translators' section, admins only: requests for access, members and roles, statistics.",
    },
    "access.signedIn": {
        text: "This section is for the Russian translation team. Request access and an admin will add you.",
        description: "Line under No access for a signed-in user who is not a member.",
    },
    "access.requested": {
        text: "Your request is sent: an admin will decide.",
        description: "Line under No access once the signed-in user has requested access.",
    },
    "access.request": {
        text: "Request access",
        description: "Button under No access: ask the admins to join the translation team.",
    },
    "access.requestFailed": {
        text: "Couldn't send the request.",
        description: "Toast when requesting access failed.",
    },
    "role.user": {
        text: "User",
        description: "Role of a section member: sees the section, proposes, agrees, remarks.",
    },
    "role.userHint": {
        text: "Proposes, agrees, remarks",
        description: "Line under the role User in the role picker.",
    },
    "role.translator": {
        text: "Translator",
        description: "Role of a section member: also approves and rejects, exports.",
    },
    "role.translatorHint": {
        text: "Also approves, rejects, exports",
        description: "Line under the role Translator in the role picker.",
    },
    "role.admin": {
        text: "Admin",
        description: "Role of a section member: everything, pack releases and the admin panel.",
    },
    "role.adminHint": {
        text: "Everything, pack releases, this panel",
        description: "Line under the role Admin in the role picker.",
    },
    "admin.failed": {
        text: "Couldn't save the change.",
        description: "Toast when a change in the admin panel failed.",
    },
    "admin.load": {
        text: "Couldn't load the admin panel.",
        description: "Load failure of a block of the admin panel.",
    },
    "admin.uid": {
        text: "uid {uid}",
        description: "Small line under a person's name in the admin panel: the game uid they signed in with.",
    },
    "admin.requests": {
        text: "Requests for access · waiting: {count}",
        description: "Heading of the admin panel's list of access requests.",
    },
    "admin.requestsEmpty": {
        text: "No requests yet.",
        description: "Shown when nobody has requested access.",
    },
    "admin.col.who": {
        text: "Who",
        description: "Column of the admin tables: the person.",
    },
    "admin.col.note": {
        text: "Note",
        description: "Column of the requests table: the note left with the request.",
    },
    "admin.col.date": {
        text: "Asked",
        description: "Column of the requests table: when the request was made.",
    },
    "admin.col.decision": {
        text: "Decision",
        description: "Column of the requests table: accept with a role or decline.",
    },
    "admin.col.role": {
        text: "Role",
        description: "Column of the members table: the member's role.",
    },
    "admin.col.added": {
        text: "Member since",
        description: "Column of the members table: when they were added.",
    },
    "admin.accept": {
        text: "Accept",
        description: "Button of a request: make the person a member with the chosen role.",
    },
    "admin.decline": {
        text: "Decline",
        description: "Button of a request: decline it.",
    },
    "admin.accepted": {
        text: "Accepted · {name}",
        description: "Badge of a request that was accepted, with who accepted it.",
    },
    "admin.declined": {
        text: "Declined · {name}",
        description: "Badge of a request that was declined, with who declined it.",
    },
    "admin.members": {
        text: "Members: {count}",
        description: "Heading of the admin panel's list of members.",
    },
    "admin.you": {
        text: "you",
        description: "Next to one's own name in the members list (one's own role and membership cannot be changed here).",
    },
    "admin.remove": {
        text: "Remove",
        description: "Button of a member: remove them from the section.",
    },
    "admin.removeTitle": {
        text: "Remove {name} from the section?",
        description: "Title of the confirmation before removing a member.",
    },
    "admin.removeHint": {
        text: "They lose access to the section. Their proposals, votes and remarks stay.",
        description: "Line of the confirmation before removing a member.",
    },
    "admin.service": {
        text: "Service",
        description: "Heading of the Admin tab's section with the import and the site texts.",
    },
    "admin.import.run": {
        text: "Run import",
        description: "Button that starts the section's import (the story, the dictionaries, the game data) in the background.",
    },
    "admin.import.running": {
        text: "Importing…",
        description: "The import button while an import runs.",
    },
    "admin.import.phase": {
        text: "{phase} · {seconds} s",
        description: "Beside the running import: its step and how long it has run.",
    },
    "admin.import.phase.starting": { text: "starting", description: "Import step." },
    "admin.import.phase.reading": { text: "reading the scripts, the dictionaries and the game data", description: "Import step." },
    "admin.import.phase.storing": { text: "storing the lines and the texts", description: "Import step." },
    "admin.import.phase.moving": { text: "moving the old edits to their places", description: "Import step." },
    "admin.import.phase.glossary": { text: "downloading the glossary and counting", description: "Import step." },
    "admin.import.phase.problems": { text: "working out the texts' problems", description: "Import step." },
    "admin.import.error": {
        text: "The last import failed: {error}",
        description: "Beside the import button when the last run failed.",
    },
    "admin.import.last": {
        text: "Last import {date}: {lines} story lines, {texts} texts, {seconds} s",
        description: "Beside the import button: the last finished import's summary.",
    },
    "admin.import.hint": {
        text: "Rebuilds the section's lines and texts from the EN scripts, the pack's dictionaries and arktr; re-runnable, about 3 minutes. Edits are kept.",
        description: "Under the import button.",
    },
    "admin.textmap.upload": {
        text: "Upload textmap",
        description: "Admin tab, Service: button that picks Kolooo's textmap file (JSON) and uploads it; the import starts after it.",
    },
    "admin.textmap.uploading": {
        text: "Uploading: {percent} % ({done} of {total})",
        description: "Under the Upload textmap button while the file goes up in parts.",
    },
    "admin.textmap.mb": { text: "{mb} MB", description: "A file's size in megabytes." },
    "admin.textmap.current": {
        text: "Now: {name} · {size} · uploaded by {who} {date}",
        description: "Beside the Upload textmap button: the textmap the import reads now.",
    },
    "admin.textmap.none": {
        text: "No textmap on the server yet: the game's Russian is the old pack's.",
        description: "Beside the Upload textmap button when no file was uploaded.",
    },
    "admin.textmap.notConfigured": {
        text: "The server has no folder for the textmap (TRANSLATORS_TEXTMAP_DIR).",
        description: "Beside the disabled Upload textmap button.",
    },
    "admin.textmap.done": {
        text: "Textmap uploaded, the import started",
        description: "Toast after a textmap's upload.",
    },
    "admin.textmap.failed": {
        text: "The upload failed: {error}",
        description: "Toast when a textmap's upload fails.",
    },
    "admin.textmap.hint": {
        text: "Kolooo's JSON file (~250 MB) with the game's Russian by key. It goes up in parts; then the import runs by itself (a few minutes). The previous file stays on the server.",
        description: "Under the Upload textmap button.",
    },
    "admin.import.phase.textmap": { text: "reading the textmap", description: "Import step." },
    "admin.siteTexts.refresh": {
        text: "Refresh site texts",
        description: "Button that loads the site's Russian around the section (header, menus, shared buttons) into the site's translations again.",
    },
    "admin.glossary.hint": {
        text: "Downloads the team's Google Sheet again ({count, plural, one {# term} other {# terms}} now) and checks the lines against it. A sheet the site reads and does not find is named here.",
        description: "Under the Refresh glossary button in the Admin tab.",
    },
    "admin.siteTexts.hint": {
        text: "The Russian of the header, menus and shared buttons shipped with the section: written where the site has no Russian yet (never over a translation made in the admin panel), the section's menu item always. Done at every start too.",
        description: "Under the Refresh site texts button.",
    },
    "admin.siteTexts.done": {
        text: "Site texts: {written} of {total} written; {unknown} unknown to the site's catalog",
        description: "Toast after Refresh site texts; unknown keys appear once the frontend's i18n sync has run.",
    },
    "admin.stats": {
        text: "Statistics",
        description: "Heading of the admin panel's statistics.",
    },
    "admin.statsHint": {
        text: "The last 7 days / in all.",
        description: "Line under the statistics heading: what the two numbers are.",
    },
    "admin.stat.proposed": {
        text: "Proposed",
        description: "Statistics: proposals made.",
    },
    "admin.stat.approved": {
        text: "Approved",
        description: "Statistics: proposals approved.",
    },
    "admin.stat.rejected": {
        text: "Rejected",
        description: "Statistics: proposals rejected.",
    },
    "admin.stat.lines": {
        text: "Lines approved (any variant)",
        description: "Statistics: approvals of any variant, the game's text included.",
    },
    "admin.stat.decisions": {
        text: "Decisions made",
        description: "Statistics column: approvals and rejections the person made.",
    },
    "admin.byPeople": {
        text: "By person",
        description: "Accessible name of the statistics table by person.",
    },
    "admin.bySections": {
        text: "By section",
        description: "Accessible name of the statistics table by section.",
    },
    "admin.notMember": {
        text: "not a member",
        description: "Role cell of a person in the statistics who is no longer a member.",
    },
    "admin.col.section": {
        text: "Section",
        description: "Column of the statistics by section.",
    },
    "admin.col.total": {
        text: "Texts",
        description: "Column of the statistics by section: how many texts.",
    },
    "admin.col.ru": {
        text: "With Russian",
        description: "Column of the statistics by section: texts the game shows in Russian.",
    },
    "admin.col.waiting": {
        text: "Waiting",
        description: "Column of the statistics by section: texts with proposals not decided.",
    },
    "admin.col.checked": {
        text: "Checked",
        description: "Column of the statistics by section: approved texts and their share.",
    },
    "admin.section.story": {
        text: "Story (lines)",
        description: "Statistics row: the story's lines.",
    },
    "admin.section.operators": {
        text: "Operators",
        description: "Statistics row: operators' texts.",
    },
    "admin.section.enemies": {
        text: "Enemies",
        description: "Statistics row: enemies' texts.",
    },
    "admin.section.stages": {
        text: "Stages",
        description: "Statistics row: stages' texts.",
    },
    "admin.section.items": {
        text: "Items",
        description: "Statistics row: items' texts.",
    },
    "admin.section.archives": {
        text: "Archives",
        description: "Statistics row: the archives' texts.",
    },
    "admin.section.other": {
        text: "Interface and other",
        description: "Statistics row: every other text.",
    },
    "state.rejected": {
        text: "Rejected",
        description: "State of a proposal in the Edits list: a translator rejected it.",
    },
    "decide.approve": {
        text: "Approve",
        description: "Action on a proposal (or the ticked ones) in the Edits list: approve it for the game.",
    },
    "decide.reject": {
        text: "Reject",
        description: "Action on a proposal (or the ticked ones): reject it, with an optional reason.",
    },
    "decide.reopen": {
        text: "Back to proposals",
        description: "Action on a rejected proposal: take the rejection back.",
    },
    "decide.menu": {
        text: "Decide",
        description: "Accessible name of the state button that opens the decision menu.",
    },
    "decide.failed": {
        text: "Couldn't save the decision.",
        description: "Toast when approving or rejecting from the list failed.",
    },
    "decide.skipped": {
        text: "Done: {done}; skipped: {skipped} (outdated or decided already).",
        description: "Toast after a decision on several proposals when some were skipped.",
    },
    "decide.rejectTitle": {
        text: "{count, plural, one {Reject the proposal?} other {Reject # proposals?}}",
        description: "Title of the reject dialog.",
    },
    "decide.rejectHint": {
        text: "The author sees the rejection and the reason. A rejected proposal leaves the line; rewriting it makes it a proposal again.",
        description: "Line of the reject dialog.",
    },
    "decide.reason": {
        text: "Reason (optional)",
        description: "Label of the reason box in the reject dialog.",
    },
    "decide.rejectedBy": {
        text: "rejected by {name}",
        description: "Line under the Rejected state: who rejected.",
    },
    "decide.reasonShown": {
        text: "Reason: {reason}",
        description: "Line under the Rejected state: the reason given.",
    },
    "decide.selected": {
        text: "Selected: {count}",
        description: "The selection bar over the Edits list.",
    },
    "decide.clear": {
        text: "Clear",
        description: "Button of the selection bar: untick every row.",
    },
    "decide.tick": {
        text: "Select this proposal",
        description: "Accessible name of a row's tick box in the Edits list.",
    },
    "decide.all": {
        text: "Select all waiting",
        description: "Accessible name of the header tick box: every proposal waiting for a decision.",
    },
    "decide.hint": {
        text: "click a state to decide; Shift+click ticks a range",
        description: "Hint after the count of the Edits list, for translators.",
    },
    "lineHistory.rejected": {
        text: "{name} rejected the proposal",
        description: "History event: a translator rejected a proposal (its reason below, if any).",
    },
    "lineHistory.reopened": {
        text: "{name} took the rejection back",
        description: "History event: a rejection taken back.",
    },
    "approved.headGame": {
        text: "Approved: the text as in the game",
        description: "Head of the approved block when the game's Russian was approved as it is.",
    },
    "approved.headVariant": {
        text: "Approved: the variant by {name}",
        description: "Head of the approved block: a proposal or a translator's variant, by its author.",
    },
    "approved.headOld": {
        text: "Approved: the old pack",
        description: "Head of the approved block when the old pack's Russian was approved.",
    },
    "approved.headAi": {
        text: "Approved: the machine translation",
        description: "Head of the approved block when the machine's variant was approved.",
    },
    "approved.headProposal": {
        text: "Approved: a proposal",
        description: "Head of the approved block when the approved proposal is gone (deleted).",
    },
    "approved.byDate": {
        text: "{name}, {date}",
        description: "Who approved and when, after the approved block's head.",
    },
    "approved.newer": {
        text: "a newer proposal exists",
        description: "Badge on the approved block: a proposal was written or rewritten after the approval.",
    },
    "approve.gameTitle": {
        text: "Keep the text as in the game?",
        description: "Title of the confirmation when the game's text is approved on a line with proposals.",
    },
    "approve.gameHint": {
        text: "{count, plural, one {The line has a proposal.} other {The line has # proposals.}} The game's text is approved as it is; the proposals stay, not approved.",
        description: "Line of the confirmation when the game's text is approved on a line with proposals.",
    },
    "approve.gameKeep": {
        text: "Keep as in the game",
        description: "Confirm button: approve the game's text as it is.",
    },
    "help.label": {
        text: "What the buttons mean",
        description: "Accessible name of the ? next to a line's action icons.",
    },
    "help.approve": {
        text: "Approve — this text goes to the game (on the game's text: keep it as it is).",
        description: "Help line: the approve button (shown to translators and admins only).",
    },
    "help.reject": {
        text: "Reject a proposal; the author sees the reason.",
        description: "Help line: the reject button (shown to translators and admins only).",
    },
    "help.propose": {
        text: "Propose your translation (from the game's text or from this variant).",
        description: "Help line: the propose icon.",
    },
    "help.remark": {
        text: "Remark — a problem in the line; it can be marked resolved. Select a fragment first to quote it.",
        description: "Help line: the remark icon.",
    },
    "help.note": {
        text: "Translator's note — a lasting explanation (about the line or one variant).",
        description: "Help line: the note icon.",
    },
    "help.history": {
        text: "History — every change of the line's translation.",
        description: "Help line: the history icon.",
    },
    "help.agree": {
        text: "Agree — vote for this variant; the number is how many agree.",
        description: "Help line: the agree icon.",
    },
    "view.button": {
        text: "View",
        description: "Button next to the filters of the Story, Search and Game sections tabs: the page's display settings.",
    },
    "view.gameOnly": {
        text: "Only as in the game",
        description: "View menu item: show only the game's text (and the English).",
    },
    "view.gameOnlyHint": {
        text: "The game's text and the English only: no proposals, approvals, variants or hints.",
        description: "Line under 'Only as in the game' in the View menu.",
    },
    "view.gameOnlyShort": {
        text: "as in the game",
        description: "Shown on the View button while 'Only as in the game' is on.",
    },
    "problem.all": {
        text: "Errors: all ({count})",
        description: "Status filter option: lines with any error (not approved), with the count.",
    },
    "problem.item": {
        text: "{name} ({count})",
        description: "Status filter option: one error, with the count.",
    },
    "problem.glossary": {
        text: "glossary form not found",
        description: "Error: the game's text lacks a glossary term's form.",
    },
    "problem.brokenTag": {
        text: "broken tag",
        description: "Error: a tag left open or broken, a stray closer, a substitution {…} lost or added.",
    },
    "problem.noHighlight": {
        text: "no highlight",
        description: "Status filter item (not an error, not in «every error»): the original has a colour tag the Russian lacks; the text is whole, and the RichTextFix plugin may colour it by its own rules. A term <$…> never counts: the game shows it plain.",
    },
    "problem.newlines": {
        text: "line breaks differ",
        description: "Error: line breaks not as in the English.",
    },
    "problem.longer": {
        text: "a proposal longer than in the game",
        description: "Error: a proposal noticeably longer than the game's text.",
    },
    "problem.gender": {
        text: "check the gender",
        description: "Status filter item (a mark to look at, not in «every error»): «я сделал» from a woman, «я рада» from a man, or the Chinese 她 / 他 against the Russian «он» / «она».",
    },
    "problem.addressCn": {
        text: "«ты» / «вы» by the Chinese",
        description: "Status filter item (a mark to look at, not in «every error»): the Chinese 您 (polite) where the Russian says ты.",
    },
    "problem.address": {
        text: "«ты» / «вы» not as in the scene",
        description: "Error: the line says ты where the speaker's neighbouring lines say вы, or the reverse.",
    },
    "checks.brokenTag": {
        text: "broken tag",
        description: "Mark on a variant: a tag broken, left open, or a substitution lost.",
    },
    "checks.brokenTagHint": {
        text: "A tag is left open or broken, a closer has nothing to close, or a tag the English lacks.",
        description: "Hint of the broken tag mark.",
    },
    "overview.counts": {
        text: "Texts: {total} · with Russian: {ru} · checked: {approved} ({share})",
        description: "The overview above a table: texts, those with Russian, those approved.",
    },
    "overview.nextUnchecked": {
        text: "Next unchecked line",
        description: "Button: scroll to the next row below that is not approved.",
    },
    "overview.noneBelow": {
        text: "No unchecked line below.",
        description: "Toast when no unchecked row is below the screen's top.",
    },
    "overview.previous": {
        text: "Previous",
        description: "Button: open the previous object of the section.",
    },
    "overview.next": {
        text: "Next",
        description: "Button: open the next object of the section.",
    },
    "places.table": {
        text: "Every place of the text",
        description: "Accessible name of the table of an entry's places (№, where, was, now, English, Chinese).",
    },
    "replace.all": {
        text: "Tick all",
        description: "Replace dialog: ticks every line that can be replaced.",
    },
    "replace.none": {
        text: "Untick all",
        description: "Replace dialog: unticks every line.",
    },
    "replace.pick": {
        text: "Replace in this line",
        description: "Replace dialog: accessible name of a line's tick box (only ticked lines get a proposal).",
    },
    "row.open": {
        text: "Open the line",
        description: "Chevron in the № cell of a folded line: shows its variants, proposals and buttons (a click on the row does the same).",
    },
    "row.fold": {
        text: "Fold the line",
        description: "Chevron in the № cell of an opened line: back to the text only (a second click or Esc does the same).",
    },
    "view.openAll": {
        text: "Open every line",
        description: "View menu: every line shows its variants, proposals and buttons at once, as before.",
    },
    "view.openAllHint": {
        text: "Off: a line shows its text and what is wrong; a click on it shows the rest.",
        description: "View menu: the hint under Open every line.",
    },
    "replaceWord.offer": {
        text: "Replace “{from}” → “{to}” in {count, plural, one {# more line} other {# more lines}}?",
        description: "Toast after a proposal changed one word for another: the other texts hold the old word too.",
    },
    "replaceWord.show": {
        text: "Show",
        description: "Toast button: opens the dialog listing the lines with the word replaced.",
    },
    "replaceWord.description": {
        text: "Each line below gets the new word in the same case as a proposal of yours; only that word changes. A line whose case is not sure is left to you.",
        description: "Line under the heading of the replace-the-word dialog.",
    },
    "replaceWord.more": {
        text: "The first {count} lines: the word stands in more.",
        description: "Replace-the-word dialog: the list stops at a limit.",
    },
    "replaceWord.glossary": {
        text: "The glossary has the old word; it may need fixing:",
        description: "Replace-the-word dialog: glossary terms whose Russian is the old word, each a link to the Glossary tab.",
    },
    "replaceWord.glossaryToo": {
        text: "The glossary has the old word: {terms}. It may need fixing.",
        description: "Toast after a proposal changed one word: the glossary terms with the old word.",
    },
    "replaceWord.glossaryOnly": {
        text: "The glossary has the old word: {terms}. It may need fixing.",
        description: "Toast after a proposal changed one word that no other line holds, but the glossary does.",
    },
    "problem.allBare": {
        text: "Errors: all",
        description: "Status filter option: lines with any error, while the count is not known yet.",
    },
    "edits.filter": {
        text: "Show by state",
        description: "Accessible name of the Edits tab's chips that filter the list by state.",
    },
    "edits.filter.all": {
        text: "All",
        description: "Edits tab chip: every row.",
    },
    "edits.filter.released": {
        text: "Released in a pack",
        description: "Edits tab chip: approved and gone out in a pack version.",
    },
    "edits.filter.empty": {
        text: "No edits in this state",
        description: "Edits tab: the chosen state chip has no rows.",
    },
    "admin.moved.title": {
        text: "Moving the edits to their places",
        description: "Admin tab, Maintenance: heading of the move of the edits made before each place had its own (one for every place of an English).",
    },
    "admin.moved.spaced": {
        text: "{count, plural, one {# edit} other {# edits}} of a text the old pack kept with spaces for line breaks moved to the game data's place of that text",
        description: "Admin tab, the move of old edits: edits made for a dictionary-only text whose game data text differs only by line breaks, moved to that place.",
    },
    "admin.moved.shared": {
        text: "{count, plural, one {# edit} other {# edits}} moved to a shared entry of the textmap (a class, a base skill, a speaker's name)",
        description: "Admin tab, the move of old edits: edits made for one place of a class, base skill or speaker's name, moved to the one textmap entry all those places share.",
    },
    "admin.moved.summary": {
        text: "{date}: {proposals} proposals for every place became {places}, one per place; {context} for one place moved to it; {approvals} approvals became {approvalPlaces} (“as in the game”: {same} the same text, {old} the old pack where the textmap has none, {outdated} outdated — the game shows another text, look at them); comments and notes {comments}, votes {votes}; not moved {unmoved}.",
        description: "Admin tab: what the move did, with its date.",
    },
    "admin.moved.none": {
        text: "Everything moved.",
        description: "Admin tab: the move left nothing.",
    },
    "admin.moved.left": {
        text: "Not moved ({count}): they stay as they were and are not shown on the lines; the next import tries again.",
        description: "Admin tab: above the list of edits the move left.",
    },
    "admin.moved.kind.proposal": {
        text: "Proposal",
        description: "Admin tab, not moved: kind.",
    },
    "admin.moved.kind.approval": {
        text: "Approval",
        description: "Admin tab, not moved: kind.",
    },
    "admin.moved.kind.comment": {
        text: "Comment",
        description: "Admin tab, not moved: kind.",
    },
    "admin.moved.kind.release": {
        text: "Released in a pack",
        description: "Admin tab, not moved: kind.",
    },
    "admin.moved.reason.place_gone": {
        text: "No place shows this English any more, and its own line is gone",
        description: "Admin tab, not moved: why.",
    },
    "admin.moved.reason.taken": {
        text: "The author has a proposal of their own at every place already",
        description: "Admin tab, not moved: why.",
    },
    "admin.moved.reason.decided": {
        text: "Every place has been approved since",
        description: "Admin tab, not moved: why.",
    },
    "admin.test.title": {
        text: "Test edits ({count})",
        description: "Admin tab, Maintenance: heading of the development account's edits (only with the development sign-in on).",
    },
    "admin.test.hint": {
        text: "Proposals and approvals of the development account (dev-translator), for cleaning the local base after a check. An approved one is withdrawn, then deleted.",
        description: "Admin tab, Maintenance: line under Test edits.",
    },
    "admin.test.table": {
        text: "Test edits",
        description: "Accessible name of the test edits table.",
    },
    "admin.test.pick": {
        text: "Delete this edit",
        description: "Accessible name of a test edit's tick box.",
    },
    "admin.test.approval": {
        text: "Approval",
        description: "Test edits: the row is an approval of another variant (the game's text, a translator's, the machine's).",
    },
    "admin.test.delete": {
        text: "Delete selected ({count})",
        description: "Test edits: deletes the ticked edits.",
    },
    "admin.test.confirmTitle": {
        text: "Delete {count, plural, one {# test edit} other {# test edits}}?",
        description: "Test edits: confirmation heading.",
    },
    "admin.test.confirm": {
        text: "Approved ones are withdrawn first. The history keeps the record.",
        description: "Test edits: confirmation text.",
    },
    "checks.nickname": {
        text: "no player nickname",
        description: "Mark: the English has the player's nickname {@nickname}, the text a word instead (e.g. «Доктор»).",
    },
    "checks.nicknameHint": {
        text: "The English shows the player's nickname here; the Russian has a word instead, so every player is called the same.",
        description: "Hover text of the no-nickname mark.",
    },
    "problem.nickname": {
        text: "no player nickname",
        description: "Status filter option: the nickname {@nickname} written as a word.",
    },
    "approve.problemsTitle": {
        text: "The text has errors ({count}). Approve anyway?",
        description: "Confirmation before approving a text with errors (glossary, tags, ты / вы…).",
    },
    "approve.problemsHint": {
        text: "The marks beside the text name them.",
        description: "Line of the approve-with-errors confirmation.",
    },
    "approve.anyway": {
        text: "Approve anyway",
        description: "Button of the approve-with-errors confirmation.",
    },
    "editor.glossary": {
        text: "Glossary: {terms} — this form is not in the text.",
        description: "Warning under the proposal box: glossary terms of the English whose Russian form the text lacks.",
    },
    "diff.tags": {
        text: "tags changed",
        description: "Compare: the texts differ only in their tags (italics, colours), which the comparison does not spell out.",
    },
    "batch.same": {
        text: "The same text at several places of “{from}”: “{to}”",
        description: "Edits list: one row for the proposals written at once at the places of one English («replace it there too»).",
    },
    "batch.all": {
        text: "Moved to its places: “{to}”",
        description: "Edits list: one row for a proposal that held for every place of an English, moved to one proposal per place ({from} is the English, not shown).",
    },
    "batch.word": {
        text: "Replacement “{from}” → “{to}”",
        description: "Edits list: one row for the proposals a word replacement made at once.",
    },
    "batch.glossary": {
        text: "Glossary form “{from}” → “{to}”",
        description: 'Edits list: one row for the proposals "Replace with the glossary\'s form" made at once.',
    },
    "batch.count": {
        text: "{entries, plural, one {# entry} other {# entries}} · places: {places}",
        description: "Edits list, a replacement's row: how many dictionary entries and story places it changes.",
    },
    "batch.approve": {
        text: "Approve all ({count})",
        description: "Edits list, a replacement's row: approves every waiting proposal of it.",
    },
    "batch.reject": {
        text: "Reject all ({count})",
        description: "Edits list, a replacement's row: rejects every waiting proposal of it.",
    },
    "batch.tick": {
        text: "Select every waiting place of the replacement",
        description: "Accessible name of a replacement row's tick box.",
    },
    "at.speakers": {
        text: "Speakers",
        description: "Where a text stands: a speaker's name in the story («Story › Speakers › chapter › scene»).",
    },
    "guest.title": {
        text: "Read only",
        description: "Banner above the section for a signed-in user outside the team: they read the game's texts only.",
    },
    "guest.description": {
        text: "You see the game's text, the English and the Chinese. To propose translations, request access.",
        description: "Banner text for a signed-in user outside the team.",
    },
    "guest.requested": {
        text: "Request under review",
        description: "Banner button (disabled) once the user's request for access waits for an admin.",
    },
    "view.gameOnlyGuest": {
        text: "Only the game's text until you have access",
        description: "View menu: why Only as in the game cannot be switched off for a user outside the team.",
    },
    "replace.pickByHand": {
        text: "Write the proposal with the text written here",
        description: "Accessible name of the tick box of a check-by-hand line in the replace dialog (ticked by typing).",
    },
    "replace.writeByHand": {
        text: "What the line becomes",
        description: "Accessible name of the box where a check-by-hand line's new text is written in the replace dialog.",
    },
    "hints.translatorAndAi": {
        text: "{name} · machine translation",
        description: "Label of a translator's variant that is the machine's too (the same text): one block for both.",
    },
    "ru.outsideTextmap": {
        text: "not carried to the game by the textmap",
        description: "Beside an old pack's text tied to no place («Без привязки») when a textmap is in use: the game no longer reads it, so nothing is proposed for it.",
    },
    "system.checked": {
        text: "checked (by the system)",
        description: "Beside a line with no letter («.....», «—», a number): nothing to translate, it counts as checked.",
    },
    "oldPack.button": { text: "Approve the old pack…", description: "Button: approve the old pack's Russian of the lines the textmap has with no translation, in a batch." },
    "oldPack.title": {
        text: "{count, plural, one {# line} other {# lines}}: no translation in the textmap, the old pack has one",
        description: "Title of the dialog approving the old pack in a batch; {count} is how many lines it offers.",
    },
    "oldPack.hint": {
        text: "The old pack's Russian is approved as it is (checked; it stays out of the export: the pack has it). Lines with errors and lines someone proposed a translation of are unticked.",
        description: "Explanation in the dialog approving the old pack in a batch.",
    },
    "oldPack.none": { text: "No such lines.", description: "The dialog approving the old pack found nothing to offer." },
    "oldPack.left": {
        text: "{count, plural, =0 {Every line is ticked.} one {# line with an error or a proposal is unticked.} other {# lines with errors or proposals are unticked.}}",
        description: "Over the list of the dialog approving the old pack: how many lines start unticked.",
    },
    "oldPack.tickAll": { text: "Tick all", description: "Button in the dialog approving the old pack: tick every line." },
    "oldPack.untickAll": { text: "Untick all", description: "Button in the dialog approving the old pack: untick every line." },
    "oldPack.tick": { text: "Approve this line", description: "Accessible name of a line's tick in the dialog approving the old pack." },
    "oldPack.table": { text: "Lines whose old pack text will be approved", description: "Accessible name of the table in the dialog approving the old pack." },
    "oldPack.proposed": { text: "has proposals", description: "Badge of a line in the dialog approving the old pack: someone proposed a translation of it." },
    "matching.button": {
        text: "Approve lines matching the game…",
        description: "Button (translators): approve as in the game every line whose variants all equal the game's text.",
    },
    "matching.title": {
        text: "{count, plural, one {# line} other {# lines}}: every variant is the game's text",
        description: "Title of the dialog: how many entries would be approved as in the game.",
    },
    "matching.hint": {
        text: "Lines where each translator's and the machine's variant is the game's text (typography aside) and nobody has proposed anything. They are approved as in the game, checked.",
        description: "Dialog text under the title.",
    },
    "matching.none": {
        text: "No such lines here.",
        description: "Dialog: nothing to approve.",
    },
    "matching.load": {
        text: "Couldn't find the lines.",
        description: "Dialog: the list failed to load.",
    },
    "matching.table": {
        text: "Lines to approve as in the game",
        description: "Accessible name of the dialog's table.",
    },
    "matching.confirm": {
        text: "Approve {count}",
        description: "Dialog's button: approve the listed lines.",
    },
    "matching.scope": {
        text: "Where",
        description: "Accessible name of the scope choice (this story / the whole chapter).",
    },
    "matching.story": {
        text: "This story",
        description: "Scope: the story open now.",
    },
    "matching.chapter": {
        text: "The whole chapter",
        description: "Scope: every story of the chapter.",
    },
    "edits.allHint": {
        text: "Every member's proposals, not only mine.",
        description: "View menu of the Edits tab: the hint under Everyone's edits.",
    },
    "admin.pages": {
        text: "Admin pages",
        description: "Accessible name of the Admin tab's inner tabs.",
    },
    "admin.page.main": {
        text: "General",
        description: "Admin inner tab: requests, members, maintenance, statistics.",
    },
    "admin.page.tags": {
        text: "Tags",
        description: "Admin inner tab: the words of the game's colour tags for the plugin's rules.",
    },
    "admin.tags.title": {
        text: "Words in colour tags",
        description: "Heading of the Admin › Tags page.",
    },
    "admin.tags.hint": {
        text: "Each English word or phrase the game colours with a tag, in how many texts, and the Russian stem the pack writes for it where its text keeps the tag. The plugin's rules are not connected yet.",
        description: "Line under the heading of Admin › Tags.",
    },
    "admin.tags.col.en": {
        text: "English in a colour tag",
        description: "Column: the English word or phrase inside a colour tag.",
    },
    "admin.tags.col.lines": {
        text: "Lines",
        description: "Column: how many texts have it in a colour tag.",
    },
    "admin.tags.col.ru": {
        text: "Russian stem in the translation",
        description: "Column: the Russian stem the pack writes for it (умеренн-, урон искусств-).",
    },
    "admin.tags.col.rule": {
        text: "Rule in the plugin",
        description: "Column: the plugin's rule for the word.",
    },
    "admin.tags.unknown": {
        text: "unknown",
        description: "The plugin's rule is not known (its rules are not read yet).",
    },
    "admin.tags.copy": {
        text: "Copy the list for Kolooo",
        description: "Button: copy the table as tab-separated text.",
    },
    "admin.tags.copied": {
        text: "Copied: {count, plural, one {# line} other {# lines}}",
        description: "Toast after copying the list.",
    },
    "admin.tags.copyFailed": {
        text: "Couldn't copy: the browser did not allow it.",
        description: "Toast when the clipboard refused.",
    },
    "admin.tags.load": {
        text: "Couldn't load the words.",
        description: "Admin › Tags: the list failed to load.",
    },
    "draft.restored": {
        text: "Draft restored",
        description: "Above the proposal box: the text typed earlier was kept in this browser and put back.",
    },
    "draft.reset": {
        text: "Reset",
        description: "Link beside «Draft restored»: drop the draft and start from the original text again.",
    },
    "at.field.nameByCode.operator": {
        text: "Operator's name · plugin entry",
        description: "Where a text stands: an operator's name written by its code (char_487_bobb) in the pack's 13_names.txt, read by the plugin.",
    },
    "at.field.nameByCode.enemy": {
        text: "Enemy's name · plugin entry",
        description: "Where a text stands: an enemy's name written by its code in the pack's 13_names.txt, read by the plugin.",
    },
    "at.field.nameByCode.item": {
        text: "Item's name · plugin entry",
        description: "Where a text stands: an item's name written by its code in the pack's 13_names.txt, read by the plugin.",
    },
    "editor.tokensLost": {
        text: "Substitutions lost: {tokens}.",
        description: "Warning under the editor (warning colour): substitutions of the English ({0}, {atk_scale:0%}) the text lacks — the game would show the text without the number.",
    },
    "editor.tokensAdded": {
        text: "Substitutions the original lacks: {tokens}.",
        description: "Warning under the editor (warning colour): substitutions the English does not have.",
    },
    "editor.tagBroken": {
        text: "A tag is broken: left open, or half a tag.",
        description: "Warning under the editor (warning colour): a tag not closed or broken.",
    },
    "tracker.meta.title": {
        text: "Translation progress",
        description: "Browser tab title of the public translation tracker (/translators/progress).",
    },
    "tracker.meta.description": {
        text: "What the ArknightsRU team has translated: the story and the operators, with the latest changes.",
        description: "Search-engine description of the public translation tracker.",
    },
    "tracker.title": {
        text: "Translation progress",
        description: "Heading of the public translation tracker.",
    },
    "tracker.description": {
        text: "Set by the translators by hand.",
        description: "One line under the tracker's heading.",
    },
    "tracker.failed": {
        text: "The progress could not be loaded.",
        description: "Load error of the translation tracker.",
    },
    "tracker.tabs.label": {
        text: "Progress views",
        description: "Accessible name of the tracker's tab strip.",
    },
    "tracker.tabs.stories": {
        text: "Stories",
        description: "Tracker tab: story chapters and events.",
    },
    "tracker.tabs.operators": {
        text: "Operators",
        description: "Tracker tab: the operators' table.",
    },
    "tracker.subs.label": {
        text: "Kinds of stories",
        description: "Accessible name of the Stories tab's sub-tabs.",
    },
    "tracker.subs.main": {
        text: "Main story",
        description: "Stories sub-tab: the main story's chapters.",
    },
    "tracker.subs.side": {
        text: "Side stories",
        description: "Stories sub-tab: side stories (events).",
    },
    "tracker.subs.collections": {
        text: "Story collections",
        description: "Stories sub-tab: story collections (vignettes).",
    },
    "tracker.status.none": {
        text: "No translation",
        description: "Tracker status: nothing translated yet.",
    },
    "tracker.status.work": {
        text: "In progress",
        description: "Tracker status: being translated.",
    },
    "tracker.status.game": {
        text: "In the game",
        description: "Tracker status: the translation is in the game.",
    },
    "tracker.changes.title": {
        text: "Latest changes",
        description: "Heading of the tracker's hand-written list of changes.",
    },
    "tracker.changes.empty": {
        text: "Nothing yet.",
        description: "The list of changes is empty.",
    },
    "tracker.changes.all": {
        text: "Show all ({count})",
        description: "Button: unfold the whole list of changes.",
    },
    "tracker.changes.fewer": {
        text: "Show fewer",
        description: "Button: fold the list of changes back.",
    },
    "tracker.filter.search": {
        text: "Operator",
        description: "Label of the operators' name search.",
    },
    "tracker.filter.searchPlaceholder": {
        text: "Name in Russian or English",
        description: "Placeholder of the operators' name search.",
    },
    "tracker.filter.status": {
        text: "Status",
        description: "Label of the status filter.",
    },
    "tracker.filter.anyStatus": {
        text: "Any status",
        description: "Status filter: no filter.",
    },
    "tracker.filter.class": {
        text: "Class",
        description: "Label of the class filter.",
    },
    "tracker.filter.anyClass": {
        text: "Any class",
        description: "Class filter: no filter.",
    },
    "tracker.filter.count": {
        text: "{count, plural, one {# operator} other {# operators}}",
        description: "How many operators the filters leave.",
    },
    "tracker.filter.none": {
        text: "No operator matches.",
        description: "The filters leave no operator.",
    },
    "tracker.more": {
        text: "Show more ({count} left)",
        description: "Button under the operators' table: the next page.",
    },
    "tracker.rarity": {
        text: "{rarity}-star",
        description: "Accessible name of an operator's rarity stars.",
    },
    "tracker.col.operator": {
        text: "Operator",
        description: "Operators table column: portrait and name.",
    },
    "tracker.col.dossier": {
        text: "Personal file",
        description: "Operators table column (as in the team's sheet): the operator's file.",
    },
    "tracker.col.moduleX": {
        text: "Module X",
        description: "Operators table column: the X module.",
    },
    "tracker.col.moduleY": {
        text: "Module Y",
        description: "Operators table column: the Y module.",
    },
    "tracker.col.moduleD": {
        text: "Module Δ",
        description: "Operators table column: the Δ module.",
    },
    "tracker.col.moduleA": {
        text: "Module α/β",
        description: "Operators table column: the α / β module.",
    },
    "tracker.col.record1": {
        text: "Operator record 1",
        description: "Operators table column: the first operator record.",
    },
    "tracker.col.record2": {
        text: "Operator record 2",
        description: "Operators table column: the second operator record.",
    },
    "tracker.absent.module": {
        text: "No such module",
        description: "Hint on an empty cell: the operator has no such module.",
    },
    "tracker.absent.record": {
        text: "No such record",
        description: "Hint on an empty cell: the operator has no such record.",
    },
    "tracker.saveFailed": {
        text: "Not saved. Try again.",
        description: "Toast: a status or a line of the changes was not saved.",
    },
    "tracker.statusOf": {
        text: "{name}: {status}. Change the status",
        description: "Accessible name of a status badge a translator clicks to change it. {name} is the chapter or the operator's column, {status} the current status.",
    },
    "tracker.summary": {
        text: "{status}: {count}",
        description: "One part of the line over the tabs, e.g. «In game: 12». {status} is the status's name, {count} how many.",
    },
    "tracker.chapterName": {
        text: "Chapter {n}: {name}",
        description: "A main story chapter's caption on the tracker, e.g. «Chapter 9: Stormwatch». {n} is the chapter's number, {name} its name.",
    },
    "tracker.changes.day": {
        text: "Date",
        description: "Label of the date of a new line of the changes.",
    },
    "tracker.changes.text": {
        text: "Change",
        description: "Label of the text of a new line of the changes.",
    },
    "tracker.changes.placeholder": {
        text: "Translation added: …",
        description: "Placeholder of the text of a new line of the changes.",
    },
    "tracker.changes.add": {
        text: "Add to changes",
        description: "Button: add the line to «Latest changes».",
    },
    "tracker.changes.delete": {
        text: "Delete the line",
        description: "Accessible name of the delete button of a line of the changes.",
    },
} satisfies MessageMap;

export const { keys } = defineMessages({ namespace, messages });
