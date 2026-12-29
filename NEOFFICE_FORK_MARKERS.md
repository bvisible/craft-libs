# Neoffice fork markers

Map of **our** divergence from upstream (`storytold/craft-libs`) in this fork (`bvisible/craft-libs`,
branch `version-15`). Everything that can carry a comment carries a `//// Neoffice — …` marker in
place: `// //// Neoffice — …` in Rust (a bare `////` is an error for clippy), `# //// Neoffice — …`
in TOML and YAML, `<!-- //// Neoffice — … -->` in Markdown. This file holds what cannot.

At the next upstream merge, `grep -rn "////"` in the source plus this file give the complete
picture of what is ours and why.

## Base of the divergence

Last upstream merge: `storytold/craft-libs` at `c09cc994` (2026-12-24, 9 631 commits after the previous base `d73e274` of 2026-12-01): the
commit WordCraft v0.22.0 pins, not the head of `main`, so that NeoDoc's `craft-proof` and Nora's two crates are of the same revision as
the interface framework it is built on. `git merge-base HEAD upstream/main` gives the base the marker check (CI "Neoffice fork markers")
compares against.

Only `crates/proof` conflicted (`affix/flags.rs`, `lang.rs`, `pack_lang.rs`): upstream added Hungarian
and suggestions for Dutch elisions. Ours was carried over it: French and the other pack languages keep
`pack_suggest`, Dutch takes upstream's elisions. `craft-nora` and `craft-nora-ui` build unchanged on upstream's newer egui fork.

The merge before it (`d73e274`, 2026-12-01, 8 145 commits after `c6db9e8` of 2026-11-12) changed none of our two crates: the workspace stays on egui 0.37 (upstream's `[patch]` of the storytold egui fork moved
from `6d518fc` to `07c2053`, same version) and `craft-ai-core`, which `craft-nora` reads behind `ai-core`, kept what we use. What it
asked for:

- `crates/proof`: upstream split `affix.rs` into `affix/` (`build`, `check`, `compact`, `compound`, `flags`, `forms`, `parse`, `tests`),
  `hunspell.rs` into `hunspell/` (`decode`, `search`) and the crate root into `languages.rs` and `user_dict.rs`, and added French of its own
  (`fr/`: elisions, accent-oriented suggestions, French grammar and typography). Our changes were carried to the new places, each still
  marked (see "2026-11-12" below), and French now takes upstream's checks with ours on top (see "2026-12-01" below).
- `Cargo.lock`: upstream's taken, then `cargo check` wrote our entries back. `README.md`: our two crate entries kept beside upstream's new
  `craft-pages`.
- `.github/workflows/workspace.yml` and `nightly.yml` (new upstream): their `schedule` is commented out. Scheduled runs go to the default
  branch, which is `version-15` in this fork, so upstream's full gate and nightly tests would run several times a day here.

The one before (`c6db9e8`, 2026-11-12, 824 commits after `ea1fbeb`) changed none of upstream's code and none of ours; three files
conflicted because both sides appended to the same place (`Cargo.toml`, `README.md`, `Cargo.lock`).

## 2026-12-30: the contract the microphone's tests read

`crates/nora-ui/testdata/dictation.contract.json` is a file we added (JSON carries no comment): the numbers and the English words of
the Neoffice design system's one microphone, copied from its `components/forms/dictation.contract.json`. `src/hearing.rs` is compared
with it. A value changes in the design system first, then here.

## 2026-12-01: French in `craft-proof`, upstream's and ours

Upstream now has French of its own (`crates/proof/src/fr/`). Where it covers what the fork had added, upstream's is taken; where the
fork's measured better or covers more, the fork's stays, on top of upstream's:

- **Spelling** (`pack_lang::is_correct`): upstream's `fr::check` (elisions written by the dictionary, a user word after an elision,
  hyphenated words), or else the fork's `decorated` (a unit's exponent `km²`, an elision before an acronym or a number `l'OTAN`, `l'2e`,
  and the same inside a hyphenated word `d'OTAN-café`); a hyphenated French word never has an empty part (`maison--école`), as upstream's.
- **Suggestions** (`pack_suggest::suggest_french`): the fork's ranking (the elision of a short word first, an elision with a correction,
  the wrong part of a hyphenated word, the first letter dearer to change) with upstream's French tuning (`fr::SUGGEST_TUNING`: where a
  missing space goes, the French letters). On NeoDoc's list of 188 real mistakes with Grammalecte 7.7, the right word comes first for
  89.9 % (86.7 % before the merge; upstream's `fr::suggest_in` alone: 89.4 %, but 36 % instead of 73 % on the short words missing their
  apostrophe), in the first three for 97.3 % (96.8 % before).
- **Grammar** (`fr_grammar::check`): upstream's French checks (`fr::grammar::check_in`: spaces French typography wants before `:` `;`
  `!` `?` and inside `« »`, French quotes, repeated words, capitals, elisions), for every French locale with or without a dictionary as
  upstream decided, plus the fork's two spacing checks upstream lacks (a space before a comma or a sentence's full stop, a run of spaces).
  The repeated-word check is now upstream's: its message is `Mot répété : « le »` with no-break spaces.
- The fork's `fra`/`fre` (ISO 639-2) stay: upstream still reads them as unknown languages.

## What the fork adds

Two crates, shared by every Neoffice editor (decision of 2026-10-13): `craft-nora`, the client core
of Nora, the Neoffice assistant (sans I/O: protocol, conversation state machine, document actions),
and `craft-nora-ui`, its egui panel. No upstream code was changed, apart from the two lines that
register them in the root `Cargo.toml` and the two lines that list them in `README.md`. They use
nothing else of this workspace, except upstream's `craft-ai-core`, which `craft-nora` reads behind its
`ai-core` feature (Nora's errors and turns in the vocabulary the Craft apps share for AI jobs, 17.10).

## 2026-11-05: the pane takes the design system's look, dictation, and a faster read

`craft-nora-ui` draws the Neoffice design system (palette light and dark, Karla and Forum, Lucide icons, Nora's sphere):
`look.rs`, `icons.rs`, `orb.rs`, `orb_rings.rs` (generated by `tools/gen_orb.py`), `fonts/`, and a microphone (`voice.rs`).
`craft-nora` learns what Nora is doing (`Activity`), turns a recording into words (`Input::Transcribe`, `Dictation`,
`protocol::STT_TRANSCRIBE`) and reads its replies and actions often right after something happened in the turn, not only in
its first fifteen seconds. The panel now needs egui 0.37 (it names widgets by their accesskit `Role`). Upstream's files touched:
`ATTRIBUTION.md` (rows for the fonts, the icons and the sphere) and `Cargo.lock` (the browser crates of the microphone).

## 2026-11-19: the microphone is let go when the pane goes away

An app whose pane closes or shows something else gives up the dictation (`NoraPanel::cancel_dictation`, `Input::CancelDictation`:
its words are forgotten). The recorder lets the microphone go by itself when the page goes out of sight or its frame is hidden, a
recording the browser ended is not sent, and a transcription that failed is said as such, not as silence. Only our two crates change.

The same day, for an app that says nothing when its pane goes away: the recorder also lets the microphone go when the panel is no
longer drawn, or drawn hidden, while the page is in sight (a watch between frames, on egui's count of passes, from the click on, the
browser's question included), when the app draws no frame at all for two seconds, and when the page is left (`pagehide`). A
recorder the browser refuses closes the microphone it was given, and a recording that ends hands no late event to a dropped
callback. Only `crates/nora-ui` changes.

Then, so that an app's tests can prove it gives a dictation up when its pane goes: `NoraPanel::dictation_under_way` says whether
one is (the microphone open or asked for, or its words on their way), and the feature `test-support` (`NoraPanel::pretend_microphone`,
for an app's dev-dependencies only) makes the panel offer its microphone outside a browser. Only `crates/nora-ui` changes.

## 2026-11-12: `craft-proof` carries French, for builds that read no folder and download nothing

Upstream's French is a Language pack that the app downloads; a build that runs in a browser can neither read a folder nor download. The fork
changes `crates/proof` so that a program can hand a dictionary over in memory, and brings back the French behaviour the fork had measured
(`bvisible/wordcraft` embeds Grammalecte 7.7 and registers it at start-up). Everything here is generic (no Neoffice-specific code or text):
each change is its own commit, marked `//// Neoffice`, and can be proposed upstream as it stands once the marker lines are taken out.

- `embedded.rs` (added file): `embed_dictionary(tag, label, aff, dic, Packing)` registers the `.aff` and `.dic` bytes of a language, plain or raw
  DEFLATE; nothing is parsed before the first check and the regions of a language (`fr-FR`, `fr-CH`) share one parsed dictionary.
  `pack_lang.rs` chooses the source: the user's dictionaries folders, then the embedded dictionary, then installed packs and the system's
  (an unreadable folder file leaves its reason and the embedded one serves); one thread reads a dictionary at a time.
- the affix engine (since the merge of 2026-12-01 in `affix/check.rs`, `affix/forms.rs`, `affix/flags.rs` and `affix.rs`, its tests in
  `affix/tests.rs`): a prefix's continuation classes license suffixes (`watts`: `watt/Um` and `PFX Um 0 0/S.`); a word in capitals with an apostrophe is the
  elided form of a capitalized stem (`L'ALLEMAGNE`); a `KEEPCASE` homonym no longer locks the stem's other homonyms (`Bit`, `Bar`, `Pi`); `adds_prefix` and
  `elisions` read the elisions a dictionary writes as prefixes.
- `pack_lang.rs`: a unit's exponent (`km²`) and an elision before an acronym or the user's word (`l'OTAN`, `d'Apple`) are not mistakes.
- `pack_suggest.rs` (added file): suggestions for a pack language with the first letter dearer to change, an elision of a word to correct
  (`dacord`) and the wrong part of a hyphenated word (`parle-t-ill`).
- `fr_grammar.rs` (added file) and `lang.rs`/`lib.rs`: French repeated-word and spacing checks with French messages; `fra` and `fre` are French.
  Since the merge of 2026-12-01 the repeated words are upstream's and `fr_grammar.rs` keeps the spacing checks only; `embedded.rs` reloads the
  pack languages through `languages::reload_pack_dictionaries` and clears the load errors through `hunspell/search.rs`.

Upstream's tests that take `fr-FR` for a language with no dictionary fail on a machine that has a system French dictionary (the engine now reads
the Mac's `fr-FR`); they pass on CI and with an empty `HOME`.

## Files that cannot carry a comment

| File | Why it is ours |
|---|---|
| `licenses/nora-ui/OFL-Karla-Forum.txt`, `licenses/nora-ui/ISC-Lucide.txt` | The licences of the pane's fonts and icons, as their authors wrote them (ATTRIBUTION.md says which file each covers). |
| `crates/nora-ui/fonts/Karla-Regular.ttf`, `crates/nora-ui/fonts/Karla-Medium.ttf`, `crates/nora-ui/fonts/Karla-Bold.ttf`, `crates/nora-ui/fonts/Forum-Latin.ttf` | Binary: the pane's fonts (Karla unmodified, Forum subset to Latin), from the design system's `fonts/`. |
| `Cargo.lock` | Lists the two added crates (`craft-nora`, `craft-nora-ui`; `craft-nora` names `craft-ai-core` among its dependencies) and the crates they need that upstream's lock lacked (the browser's `js-sys`, `wasm-bindgen-futures`, `image` for the preview). On a merge conflict, take upstream's file and run `cargo check`: cargo writes our two entries back. |
