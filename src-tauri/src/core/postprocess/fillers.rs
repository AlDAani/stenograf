use super::lexicon::{is_abbreviation, is_hesitation, BOUNDED_FILLERS};
use super::rebuild::rebuild;
use super::words::{has_clause_punct, has_sentence_end, tokenize, Token};

/// Where a piece of text stands in a longer speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FillerContext {
    /// The piece begins a clause: the speech starts here or the previous
    /// piece ended a sentence. Otherwise a leading "ну" or "вот" is mid-sentence.
    pub starts_clause: bool,
    /// The end of the piece ends a clause even without punctuation there.
    pub ends_clause: bool,
}

impl FillerContext {
    pub const WHOLE_TEXT: FillerContext = FillerContext { starts_clause: true, ends_clause: true };
}

/// Removes hesitations and Russian discourse fillers only where they are
/// clearly fillers, collapses a word repeated right after itself, and tidies
/// the punctuation left behind. When unsure, the word stays.
///
/// - Hesitations ("э", "эм", "ммм", "хм", "э-э", "uh", "um", "erm", "hmm") go
///   wherever they stand as a word; "er", "err" and capitals ("ЭМ", "UM") stay.
/// - "ну" goes at a clause start when a word of the same sentence follows and
///   it is not "ну и" or "ну ну": "Ну?", "Ну и что?", "это ну очень" stay.
/// - "вот", "типа", "короче", "как бы", "так сказать", "в общем", "это самое"
///   go only when set off on both sides by clause punctuation or the text
///   edge; in raw unpunctuated output they stay.
/// - English discourse markers ("you know", "I mean", "like", "so", "well")
///   and "то есть" always stay.
/// - Hyphenated words are one token, so nothing is cut out of another word.
/// - A repeat with only spaces between ("на на") collapses, except numbers
///   and the words in `KEEP_REPEATS`.
/// - Only the text around a removed word is tidied (" .NET", "useState()" and
///   blank lines elsewhere are untouched); a removed capitalized opener hands
///   its capital to the next plain word of the same script.
/// - A text that would lose every word comes back unchanged, and a text with
///   nothing removed comes back byte for byte.
pub fn remove_fillers(text: &str) -> String {
    let cleaned = remove_fillers_in(text, FillerContext::WHOLE_TEXT);
    if cleaned.is_empty() {
        text.to_string()
    } else {
        cleaned
    }
}

/// [`remove_fillers`] for one piece of a longer speech: the text edges count
/// as clause edges only as `ctx` says, and a piece made only of fillers comes
/// back empty so the caller can drop it.
pub(crate) fn remove_fillers_in(text: &str, ctx: FillerContext) -> String {
    let (tokens, trailing) = tokenize(text);
    if tokens.is_empty() {
        return text.to_string();
    }
    let removed = mark_fillers(&tokens, trailing, ctx);
    if removed.iter().all(|r| *r) {
        return String::new();
    }
    rebuild(text, &tokens, trailing, &removed)
}

fn mark_fillers(tokens: &[Token<'_>], trailing: &str, ctx: FillerContext) -> Vec<bool> {
    let n = tokens.len();
    let mut removed = vec![false; n];
    // Word i was removed at a clause start, so the next word starts a clause too.
    let mut chain_left = vec![false; n];
    let boundary_right = |j: usize| {
        if j + 1 == n {
            ctx.ends_clause || has_clause_punct(trailing)
        } else {
            has_clause_punct(tokens[j + 1].lead)
        }
    };

    let mut i = 0;
    while i < n {
        let left = (i == 0 && ctx.starts_clause)
            || has_clause_punct(tokens[i].lead)
            || (i > 0 && removed[i - 1] && chain_left[i - 1]);
        let word = tokens[i].lower.as_str();

        if is_hesitation(word) && !is_abbreviation(tokens[i].word) {
            removed[i] = true;
            chain_left[i] = left;
            i += 1;
            continue;
        }

        if word == "ну"
            && left
            && i + 1 < n
            && !has_sentence_end(tokens[i + 1].lead)
            && !matches!(tokens[i + 1].lower.as_str(), "и" | "ну")
        {
            removed[i] = true;
            chain_left[i] = true;
            i += 1;
            continue;
        }

        let matched = if left { bounded_filler_len(tokens, i, &boundary_right) } else { 0 };
        for o in 0..matched {
            removed[i + o] = true;
            chain_left[i + o] = true;
        }
        i += matched.max(1);
    }
    removed
}

fn bounded_filler_len(
    tokens: &[Token<'_>],
    i: usize,
    boundary_right: &dyn Fn(usize) -> bool,
) -> usize {
    for phrase in BOUNDED_FILLERS {
        let k = phrase.len();
        if i + k > tokens.len() {
            continue;
        }
        let words_match = (0..k).all(|o| tokens[i + o].lower == phrase[o]);
        // Only spaces inside a phrase: "как, бы" is not "как бы".
        let tight = (1..k).all(|o| tokens[i + o].lead.trim().is_empty());
        if words_match && tight && boundary_right(i + k - 1) {
            return k;
        }
    }
    0
}
