// //// Neoffice — added file (no upstream equivalent)
//! The spacing checks the fork adds to upstream's French grammar ([`crate::fr::grammar`]) for the French
//! [`crate::ProofLang::Pack`] languages (`fr`, `fr-CH`…): a space before a comma or before the full stop that ends a sentence, and a
//! run of spaces. Upstream's French checks report the spaces French typography wants (before `:` `;` `!` `?`, inside `« »`), repeated
//! words, capitals and elisions, but neither of these two, which English's checks report. In French a space before `:`, `;`, `!` and
//! `?` is right, so only the comma and the full stop are looked at here.

use crate::{Issue, IssueKind, ProofLang};

fn issue(lang: ProofLang, start: usize, end: usize, message: String, suggestions: Vec<String>) -> Issue {
    Issue { start, end, kind: IssueKind::Grammar, message, suggestions, lang }
}

/// The grammar issues of `text` as French ones of the language `lang`: upstream's French checks and these spacing checks, in order.
pub(crate) fn check(text: &str, lang: ProofLang) -> Vec<Issue> {
    let mut issues = crate::fr::grammar::check_in(text, lang);
    spaces(text, lang, &mut issues);
    issues.sort_by_key(|i| (i.start, i.end));
    issues
}

fn spaces(text: &str, lang: ProofLang, v: &mut Vec<Issue>) {
    for (i, c) in text.char_indices() {
        if c != ' ' {
            continue;
        }
        let rest = text.get(i + 1..).unwrap_or("");
        let mut it = rest.chars();
        let Some(p) = it.next() else { continue };
        let after = it.next();
        // ` ...` is an ellipsis, ` .5` a number, ` .pdf` and ` .ch` an extension or a domain; a comma, or a full stop that ends a
        // sentence, never takes a space before it.
        let flag = match p {
            ',' => true,
            '.' => after.is_none_or(|a| a.is_whitespace() || matches!(a, '"' | '”' | '»' | '’' | ')' | ']')),
            _ => false,
        };
        if flag {
            v.push(issue(lang, i, i + 1 + p.len_utf8(), "Espace avant la ponctuation".into(), vec![p.to_string()]));
        }
    }
    // A run of spaces is one issue over the whole run: the fix (one space) leaves no other.
    for run in crate::space_runs(text) {
        v.push(issue(lang, run.start, run.end, "Espace en trop".into(), vec![" ".into()]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn french() -> ProofLang {
        ProofLang::from_tag(Some("fr-CH"))
    }

    /// The text each issue covers, with its message.
    fn found(text: &str) -> Vec<(String, String)> {
        check(text, french()).into_iter().map(|i| (text.get(i.start..i.end).unwrap_or("?").to_string(), i.message)).collect()
    }

    #[test]
    fn a_space_before_a_comma_or_a_full_stop_and_a_run_of_spaces_are_reported() {
        let issues = found("Le chat dort ,  bien.");
        assert!(issues.contains(&(" ,".into(), "Espace avant la ponctuation".into())), "{issues:?}");
        assert!(issues.contains(&("  ".into(), "Espace en trop".into())), "{issues:?}");
        // A space before a full stop that ends the sentence is reported too.
        assert!(found("Il est parti .").contains(&(" .".into(), "Espace avant la ponctuation".into())));
        // A run of three spaces is one issue over the three.
        let runs = check("a   b", french());
        let spaces: Vec<_> = runs.iter().filter(|i| i.message == "Espace en trop").map(|i| (i.start, i.end)).collect();
        assert_eq!(spaces, [(1, 4)], "{runs:?}");
        // Upstream's French checks run beside them, in order.
        let both = check("Le le chat dort ,  bien.", french());
        assert!(both.windows(2).all(|w| (w[0].start, w[0].end) <= (w[1].start, w[1].end)), "{both:?}");
        assert!(both.iter().any(|i| i.message.starts_with("Mot répété")), "{both:?}");
        assert!(both.iter().all(|i| i.lang == french() && i.kind == IssueKind::Grammar));
    }

    #[test]
    fn french_spacing_is_left_alone() {
        for text in [
            "Quoi ? Pas de réponse : rien ; tant pis !",
            "Le chat, le chien et le chat.",
            "Et puis... non. Le prix est de .5 franc.",
            "Enregistrez le fichier au format .pdf puis envoyez-le à l'adresse .ch indiquée.",
        ] {
            let ours: Vec<_> = found(text).into_iter().filter(|(_, m)| m == "Espace avant la ponctuation" || m == "Espace en trop").collect();
            assert!(ours.is_empty(), "{text}: {ours:?}");
        }
    }

    /// The paragraph checks reach them through the public entry points, for every French region and no other language, as upstream's
    /// French checks are reached: with or without a dictionary.
    #[test]
    fn they_are_the_grammar_of_the_french_pack_languages() {
        let text = "Il a dit ,  oui.";
        for tag in ["fr", "fr-CH", "fr-FR", "fr-CA", "fra"] {
            let lang = ProofLang::from_tag(Some(tag));
            let messages: Vec<String> = crate::check_grammar_in(text, lang).into_iter().map(|i| i.message).collect();
            assert!(
                messages.iter().any(|m| m == "Espace avant la ponctuation") && messages.iter().any(|m| m == "Espace en trop"),
                "{tag}: {messages:?}"
            );
        }
        let dutch = crate::check_grammar_in(text, ProofLang::from_tag(Some("nl-NL")));
        assert!(dutch.iter().all(|i| i.message != "Espace avant la ponctuation" && i.message != "Espace en trop"), "{dutch:?}");
    }

    proptest::proptest! {
        #[test]
        fn never_panics_and_ranges_are_valid(s in "\\PC{0,80}") {
            for issue in check(&s, french()) {
                proptest::prop_assert!(issue.start <= issue.end && issue.end <= s.len());
                proptest::prop_assert!(s.is_char_boundary(issue.start) && s.is_char_boundary(issue.end));
            }
        }
    }
}
