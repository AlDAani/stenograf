use regex::Regex;

use crate::core::types::Transcript;

pub(super) struct SearchText {
    norm_title: String,
    /// Normalized segment texts joined by '\n'. Whitespace inside a segment
    /// becomes ' ', so '\n' only separates segments and a query term (which
    /// has no whitespace) never matches across two of them.
    norm_text: String,
    seg_starts: Vec<usize>,
}

impl SearchText {
    pub(super) fn build(t: &Transcript) -> SearchText {
        let mut norm_text = String::new();
        let mut seg_starts = Vec::with_capacity(t.segments.len());
        for (i, seg) in t.segments.iter().enumerate() {
            if i > 0 {
                norm_text.push('\n');
            }
            seg_starts.push(norm_text.len());
            push_normalized(&mut norm_text, &seg.text);
        }
        norm_text.shrink_to_fit();
        SearchText { norm_title: normalize(&t.title), norm_text, seg_starts }
    }

    #[cfg(test)]
    pub(super) fn heap_bytes(&self) -> usize {
        self.norm_text.capacity()
            + self.norm_title.capacity()
            + self.seg_starts.capacity() * std::mem::size_of::<usize>()
    }

    fn segment(&self, i: usize) -> &str {
        let start = self.seg_starts[i];
        let end = self.seg_starts.get(i + 1).map_or(self.norm_text.len(), |next| next - 1);
        &self.norm_text[start..end]
    }

    /// Indices of matching segments in order, at most `limit`. A title that
    /// contains every term contributes segment 0.
    pub(super) fn matching_segments(&self, query: &Query, limit: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if limit == 0 {
            return out;
        }
        let title_match = query.all_in(&self.norm_title);
        if title_match {
            out.push(0);
        }
        // The whole-text check is a SIMD substring search: most transcripts
        // drop out here without looking at single segments.
        if out.len() >= limit
            || self.seg_starts.is_empty()
            || !query.finders.iter().all(|f| f.is_match(&self.norm_text))
        {
            return out;
        }
        let mut last = None;
        for m in query.finders[query.anchor].find_iter(&self.norm_text) {
            // seg_starts[0] == 0 <= m.start(), so the partition point is >= 1.
            let seg = self.seg_starts.partition_point(|&s| s <= m.start()) - 1;
            if last == Some(seg) {
                continue;
            }
            last = Some(seg);
            if title_match && seg == 0 {
                continue;
            }
            if query.all_in(self.segment(seg)) {
                out.push(seg);
                if out.len() >= limit {
                    break;
                }
            }
        }
        out
    }
}

/// Normalized, de-duplicated terms, each with a literal matcher for scanning
/// whole transcripts.
pub(super) struct Query {
    terms: Vec<String>,
    finders: Vec<Regex>,
    /// The longest term, usually the rarest, drives the walk over matches.
    anchor: usize,
}

impl Query {
    /// `None` for an empty or whitespace-only query.
    pub(super) fn new(query: &str) -> Option<Query> {
        let terms = query_terms(query);
        if terms.is_empty() {
            return None;
        }
        // An escaped literal fails only past the regex size limit (a pasted
        // megabyte), and such a query matches nothing useful anyway.
        let finders = terms
            .iter()
            .map(|t| Regex::new(&regex::escape(t)))
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let anchor = terms.iter().enumerate().max_by_key(|(_, t)| t.len()).map_or(0, |(i, _)| i);
        Some(Query { terms, finders, anchor })
    }

    fn all_in(&self, text: &str) -> bool {
        self.terms.iter().all(|t| text.contains(t.as_str()))
    }
}

/// Lowercase, ё → е, any whitespace → ' '.
fn push_normalized(out: &mut String, s: &str) {
    for c in s.chars() {
        if c.is_whitespace() {
            out.push(' ');
            continue;
        }
        for lc in c.to_lowercase() {
            out.push(if lc == 'ё' { 'е' } else { lc });
        }
    }
}

fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    push_normalized(&mut out, s);
    out
}

fn query_terms(query: &str) -> Vec<String> {
    let norm = normalize(query);
    let mut terms: Vec<String> = Vec::new();
    for t in norm.split_whitespace() {
        if !terms.iter().any(|x| x == t) {
            terms.push(t.to_string());
        }
    }
    terms
}
