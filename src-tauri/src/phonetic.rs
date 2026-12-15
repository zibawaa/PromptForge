use std::collections::{HashMap, HashSet};

use crate::dictionary::{self, DICTIONARY_ENTRIES};
use crate::models::EngineProfile;

/// Pure-Rust phonetic encoder (inspired by Double Metaphone) tailored for
/// English technical & programming vocabulary recovered from Whisper ASR.
pub fn double_metaphone(input: &str) -> (String, String) {
    let clean: String = input
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if clean.is_empty() {
        return (String::new(), String::new());
    }

    let chars: Vec<char> = clean.chars().collect();
    let len = chars.len();
    let mut primary = String::with_capacity(12);
    let mut secondary = String::with_capacity(12);
    let mut i = 0usize;

    let is_vowel = |c: char| matches!(c, 'A' | 'E' | 'I' | 'O' | 'U' | 'Y');
    let at = |idx: usize| -> Option<char> { chars.get(idx).copied() };

    if clean.starts_with("GN")
        || clean.starts_with("KN")
        || clean.starts_with("PN")
        || clean.starts_with("WR")
        || clean.starts_with("PS")
    {
        i += 1;
    }
    if at(0) == Some('X') {
        primary.push('S');
        secondary.push('S');
        i += 1;
    }

    while i < len && primary.len() < 12 {
        let ch = chars[i];
        let next = at(i + 1);
        let prev = if i > 0 { at(i - 1) } else { None };

        if is_vowel(ch) {
            if i == 0 {
                primary.push('A');
                secondary.push('A');
            }
            i += 1;
            continue;
        }

        match ch {
            'B' => {
                primary.push('P');
                secondary.push('P');
                i += if next == Some('B') { 2 } else { 1 };
            }
            'C' => {
                if next == Some('H') {
                    primary.push('X');
                    secondary.push('K');
                    i += 2;
                } else if matches!(next, Some('I' | 'E' | 'Y')) {
                    primary.push('S');
                    secondary.push('S');
                    i += 1;
                } else if next == Some('K') || next == Some('Q') {
                    primary.push('K');
                    secondary.push('K');
                    i += 2;
                } else {
                    primary.push('K');
                    secondary.push('K');
                    i += if next == Some('C') { 2 } else { 1 };
                }
            }
            'D' => {
                if next == Some('G') && matches!(at(i + 2), Some('E' | 'I' | 'Y')) {
                    primary.push('J');
                    secondary.push('J');
                    i += 3;
                } else {
                    primary.push('T');
                    secondary.push('T');
                    i += if next == Some('D') { 2 } else { 1 };
                }
            }
            'F' => {
                primary.push('F');
                secondary.push('F');
                i += if next == Some('F') { 2 } else { 1 };
            }
            'G' => {
                if next == Some('H') {
                    if i > 0 && !is_vowel(prev.unwrap_or('A')) {
                        i += 2;
                    } else if i == 0 {
                        primary.push('K');
                        secondary.push('K');
                        i += 2;
                    } else {
                        i += 2;
                    }
                } else if next == Some('N') {
                    if i == 1 && is_vowel(prev.unwrap_or('B')) {
                        primary.push_str("KN");
                        secondary.push('N');
                    } else {
                        primary.push('N');
                        secondary.push_str("KN");
                    }
                    i += 2;
                } else if matches!(next, Some('E' | 'I' | 'Y')) {
                    primary.push('J');
                    secondary.push('K');
                    i += 1;
                } else {
                    primary.push('K');
                    secondary.push('K');
                    i += if next == Some('G') { 2 } else { 1 };
                }
            }
            'H' => {
                if (i == 0 || is_vowel(prev.unwrap_or('B'))) && is_vowel(next.unwrap_or('B')) {
                    primary.push('H');
                    secondary.push('H');
                }
                i += 1;
            }
            'J' => {
                primary.push('J');
                secondary.push('H');
                i += if next == Some('J') { 2 } else { 1 };
            }
            'K' => {
                primary.push('K');
                secondary.push('K');
                i += if next == Some('K') { 2 } else { 1 };
            }
            'L' => {
                primary.push('L');
                secondary.push('L');
                i += if next == Some('L') { 2 } else { 1 };
            }
            'M' => {
                primary.push('M');
                secondary.push('M');
                i += if next == Some('M') { 2 } else { 1 };
            }
            'N' => {
                primary.push('N');
                secondary.push('N');
                i += if next == Some('N') { 2 } else { 1 };
            }
            'P' => {
                if next == Some('H') {
                    primary.push('F');
                    secondary.push('F');
                    i += 2;
                } else {
                    primary.push('P');
                    secondary.push('P');
                    i += if matches!(next, Some('P' | 'B')) { 2 } else { 1 };
                }
            }
            'Q' => {
                primary.push('K');
                secondary.push('K');
                i += if next == Some('Q') { 2 } else { 1 };
            }
            'R' => {
                primary.push('R');
                secondary.push('R');
                i += if next == Some('R') { 2 } else { 1 };
            }
            'S' => {
                if next == Some('H') {
                    primary.push('X');
                    secondary.push('X');
                    i += 2;
                } else if next == Some('C') && matches!(at(i + 2), Some('I' | 'E' | 'Y')) {
                    primary.push('S');
                    secondary.push('S');
                    i += 2;
                } else if (next == Some('I') && matches!(at(i + 2), Some('O' | 'A')))
                    || clean[i..].starts_with("TION")
                {
                    primary.push('X');
                    secondary.push('S');
                    i += 1;
                } else {
                    primary.push('S');
                    secondary.push('S');
                    i += if matches!(next, Some('S' | 'Z')) { 2 } else { 1 };
                }
            }
            'T' => {
                if next == Some('H') {
                    primary.push('0');
                    secondary.push('T');
                    i += 2;
                } else if next == Some('I') && matches!(at(i + 2), Some('O' | 'A')) {
                    primary.push('X');
                    secondary.push('X');
                    i += 3;
                } else {
                    primary.push('T');
                    secondary.push('T');
                    i += if matches!(next, Some('T' | 'D')) { 2 } else { 1 };
                }
            }
            'V' => {
                primary.push('F');
                secondary.push('F');
                i += if next == Some('V') { 2 } else { 1 };
            }
            'W' => {
                if is_vowel(next.unwrap_or('B')) {
                    primary.push('A');
                    secondary.push('F');
                }
                i += 1;
            }
            'X' => {
                primary.push_str("KS");
                secondary.push_str("KS");
                i += if next == Some('X') { 2 } else { 1 };
            }
            'Z' => {
                primary.push('S');
                secondary.push('S');
                i += if next == Some('Z') { 2 } else { 1 };
            }
            _ => {
                i += 1;
            }
        }
    }

    (primary, secondary)
}

#[derive(Debug, Clone)]
pub struct PhoneticEntry {
    pub replacement: String,
    pub canonical: String,
    pub word_count: usize,
    pub phonetic_key: String,
}

#[derive(Debug, Clone)]
pub struct PhoneticRecovery {
    pub original: String,
    pub replacement: String,
    pub canonical: String,
    pub reason: String,
}

/// Symmetric-Delete index over Double Metaphone phonetic keys (edit distance <= 1).
pub struct PhoneticSymSpell {
    deletes: HashMap<String, Vec<usize>>,
    entries: Vec<PhoneticEntry>,
    known_exact_words: HashSet<String>,
}

impl PhoneticSymSpell {
    pub fn build(profile: Option<&EngineProfile>) -> Self {
        let mut entries: Vec<PhoneticEntry> = Vec::new();
        let mut seen = HashSet::new();
        let mut known_exact_words = HashSet::new();

        let mut push_term = |surface: &str, canonical: &str| {
            let trimmed = surface.trim();
            if trimmed.len() < 5 {
                return;
            }
            known_exact_words.insert(trimmed.to_lowercase());
            for tok in trimmed.split_whitespace() {
                if tok.len() >= 5 {
                    known_exact_words.insert(tok.to_lowercase());
                }
            }
            let wc = trimmed.split_whitespace().count();
            if wc == 0 || wc > 4 {
                return;
            }
            let (p_key, _) = phrase_phonetic_key(trimmed);
            if p_key.len() < 3 || (p_key.len() == 3 && trimmed.len() < 6) {
                return;
            }
            let dedup = format!("{}|{}", trimmed.to_lowercase(), p_key);
            if seen.insert(dedup) {
                entries.push(PhoneticEntry {
                    replacement: trimmed.to_string(),
                    canonical: canonical.to_string(),
                    word_count: wc,
                    phonetic_key: p_key,
                });
            }
        };

        // 1. High-value multi-word & rare single technical ASR targets
        let builtin_phonetics: &[(&str, &str)] = &[
            ("Cascaded Shadow Maps", "Cascaded Shadow Maps (CSM)"),
            ("Global Illumination", "Global Illumination (GI)"),
            ("Ambient Occlusion", "Ambient Occlusion (SSAO / GTAO)"),
            ("Screen Space Reflections", "Screen-Space Reflections (SSR)"),
            ("Frustum Culling", "Frustum Culling"),
            ("Occlusion Culling", "Occlusion Culling"),
            ("Subsurface Scattering", "Subsurface Scattering (SSS)"),
            ("PostgreSQL", "PostgreSQL"),
            ("Kubernetes", "Kubernetes"),
            ("Nanite", "Unreal Nanite Virtualized Geometry"),
            ("Tessellation", "Tessellation"),
            ("Anisotropic Filtering", "Anisotropic Filtering"),
            ("Statechart", "Statechart FSM"),
            ("RenderGraph", "RenderGraph Pass"),
            ("Vulkan", "Vulkan"),
            ("DirectX", "DirectX 12"),
            ("WebGPU", "WebGPU"),
            ("Rollback Netcode", "Rollback Netcode"),
            ("Fixed Timestep", "Fixed-Timestep Simulation"),
        ];
        for &(surf, can) in builtin_phonetics {
            push_term(surf, can);
        }

        // 2. Clean canonical terms from dictionary (stripping trailing acronyms in parens)
        for entry in DICTIONARY_ENTRIES {
            let clean = entry
                .canonical
                .split('(')
                .next()
                .unwrap_or(entry.canonical)
                .split('/')
                .next()
                .unwrap_or(entry.canonical)
                .trim();
            push_term(clean, entry.canonical);
        }

        // 3. Scanned EngineProfile symbols (split CamelCase to spoken words + raw identifier)
        if let Some(p) = profile {
            for sym in p.symbols.iter().take(120) {
                let words = dictionary::split_identifier_words(sym);
                if words.len() >= 6 {
                    push_term(&words, sym);
                }
            }
        }

        let mut deletes: HashMap<String, Vec<usize>> = HashMap::new();
        for (idx, item) in entries.iter().enumerate() {
            deletes.entry(item.phonetic_key.clone()).or_default().push(idx);
            if item.phonetic_key.len() >= 4 {
                for del in generate_deletes_1(&item.phonetic_key) {
                    deletes.entry(del).or_default().push(idx);
                }
            }
        }

        Self {
            deletes,
            entries,
            known_exact_words,
        }
    }

    pub fn lookup(&self, phrase: &str, expected_words: Option<usize>) -> Option<&PhoneticEntry> {
        let phrase_lower = phrase.trim().to_lowercase();
        if self.known_exact_words.contains(&phrase_lower) {
            return None;
        }
        let has_digits_in_phrase = phrase_lower.chars().any(|c| c.is_ascii_digit());
        let subtokens: Vec<&str> = phrase_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty())
            .collect();
        if !subtokens.is_empty()
            && subtokens
                .iter()
                .all(|w| w.len() >= 5 && self.known_exact_words.contains(*w))
        {
            return None;
        }
        if subtokens.len() >= 2
            && subtokens
                .windows(2)
                .any(|w| self.known_exact_words.contains(&format!("{} {}", w[0], w[1])))
        {
            return None;
        }

        let (p1, p2) = phrase_phonetic_key(phrase);
        if p1.len() < 3 {
            return None;
        }

        let mut query_keys: Vec<String> = vec![p1.clone()];
        if !p2.is_empty() && p2 != p1 {
            query_keys.push(p2);
        }
        if p1.len() >= 4 {
            query_keys.extend(generate_deletes_1(&p1));
        }

        let mut best: Option<(i32, &PhoneticEntry)> = None;
        let mut seen_idx = HashSet::new();

        for qk in query_keys {
            let Some(bucket) = self.deletes.get(&qk) else {
                continue;
            };
            for &idx in bucket {
                if !seen_idx.insert(idx) {
                    continue;
                }
                let entry = &self.entries[idx];
                if has_digits_in_phrase != entry.replacement.chars().any(|c| c.is_ascii_digit()) {
                    continue;
                }
                if let Some(wc) = expected_words {
                    if entry.word_count >= 2 && entry.word_count.abs_diff(wc) > 1 {
                        continue;
                    }
                }
                let dist = edit_distance(&p1, &entry.phonetic_key);
                if dist > 1 || (dist == 1 && entry.phonetic_key.len() < 3) {
                    continue;
                }
                if entry.replacement.eq_ignore_ascii_case(phrase.trim()) {
                    continue;
                }
                let compact_phrase: String = phrase_lower
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .collect();
                let compact_rep: String = entry
                    .replacement
                    .to_lowercase()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .collect();
                if compact_phrase == compact_rep {
                    continue;
                }
                let surface_sim = dictionary::levenshtein_similarity(&compact_phrase, &compact_rep);
                let same_first = compact_phrase.chars().next() == compact_rep.chars().next();
                // Guard against unrelated short collisions while allowing genuine phonetic ASR splits
                // (e.g., "cast gated shadow maps" -> "Cascaded Shadow Maps", "post grass q l" -> "PostgreSQL", "nano light" -> "Nanite")
                let min_sim = if dist == 0 {
                    0.52
                } else if entry.word_count == 1
                    && expected_words.unwrap_or(1) >= 2
                    && entry.replacement.len() >= 6
                    && same_first
                {
                    0.44
                } else {
                    0.68
                };
                if surface_sim < min_sim {
                    continue;
                }
                let score = (if dist == 0 { 100 } else { 70 }) + (surface_sim * 40.0) as i32;
                if best.is_none_or(|(bs, _)| score > bs) {
                    best = Some((score, entry));
                }
            }
        }

        best.map(|(_, e)| e)
    }
}

fn generate_deletes_1(key: &str) -> Vec<String> {
    let chars: Vec<char> = key.chars().collect();
    let mut out = Vec::with_capacity(chars.len());
    for skip in 0..chars.len() {
        let mut s = String::with_capacity(chars.len() - 1);
        for (i, &c) in chars.iter().enumerate() {
            if i != skip {
                s.push(c);
            }
        }
        out.push(s);
    }
    out
}

pub fn phrase_phonetic_key(phrase: &str) -> (String, String) {
    let mut p1 = String::new();
    let mut p2 = String::new();
    for raw_tok in phrase.split(|c: char| !c.is_alphanumeric()) {
        if raw_tok.is_empty() {
            continue;
        }
        let (k1, k2) = double_metaphone(raw_tok);
        p1.push_str(&k1);
        p2.push_str(&k2);
    }
    (p1, p2)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let va: Vec<char> = a.chars().collect();
    let vb: Vec<char> = b.chars().collect();
    if va.is_empty() {
        return vb.len();
    }
    if vb.is_empty() {
        return va.len();
    }
    let mut prev: Vec<usize> = (0..=vb.len()).collect();
    let mut curr = vec![0usize; vb.len() + 1];
    for (i, &ca) in va.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in vb.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[vb.len()]
}

/// Scans an ASR transcript for multi-word (2..=4 word) and single-word phonetic distortions
/// of technical terms using Double Metaphone + SymSpell lookup.
pub fn recover_phonetic_terms(
    input: &str,
    profile: Option<&EngineProfile>,
) -> (String, Vec<PhoneticRecovery>) {
    let index = PhoneticSymSpell::build(profile);
    let words: Vec<&str> = input.split_whitespace().collect();
    if words.is_empty() {
        return (input.to_string(), Vec::new());
    }

    let mut out_parts: Vec<String> = Vec::with_capacity(words.len());
    let mut recoveries: Vec<PhoneticRecovery> = Vec::new();
    let mut i = 0usize;

    while i < words.len() {
        let mut matched_span = None;

        for win in [4usize, 3, 2, 1] {
            if i + win > words.len() {
                continue;
            }
            let slice = &words[i..i + win];
            let trailing_punct = slice
                .last()
                .and_then(|w| w.chars().last())
                .filter(|c| matches!(c, ',' | '.' | '?' | '!' | ';' | ':'));

            let clean_words: Vec<String> = slice
                .iter()
                .map(|w| {
                    w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-')
                        .to_string()
                })
                .collect();
            if clean_words.iter().any(|w| w.is_empty()) {
                continue;
            }
            let joined = clean_words.join(" ");
            if win == 1 && joined.len() < 6 {
                continue;
            }

            if let Some(entry) = index.lookup(&joined, Some(win)) {
                // Prefer preserving capitalization if original wasn't lowercase or replacement is proper noun
                let mut rep = if entry.canonical.starts_with("UShadow") || entry.canonical.starts_with("Parry") {
                    entry.canonical.clone()
                } else {
                    entry.replacement.clone()
                };
                if let Some(p) = trailing_punct {
                    rep.push(p);
                }
                let orig_raw = slice.join(" ");
                matched_span = Some((win, orig_raw, rep, entry.canonical.clone()));
                break;
            }
        }

        if let Some((win, orig_raw, rep, canonical)) = matched_span {
            recoveries.push(PhoneticRecovery {
                original: orig_raw,
                replacement: rep.clone(),
                canonical,
                reason: "Double Metaphone + SymSpell phonetic ASR recovery".to_string(),
            });
            out_parts.push(rep);
            i += win;
        } else {
            out_parts.push(words[i].to_string());
            i += 1;
        }
    }

    (out_parts.join(" "), recoveries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_double_metaphone_phonetically() {
        let (k1, _) = double_metaphone("Cascaded");
        let (k2, _) = double_metaphone("Castgated");
        assert!(edit_distance(&k1, &k2) <= 1, "k1={k1}, k2={k2}");
        let (p1, _) = phrase_phonetic_key("post grass Q L");
        let (p2, _) = phrase_phonetic_key("PostgreSQL");
        assert_eq!(p1, p2);
    }

    #[test]
    fn recovers_multiword_phonetic_asr_errors() {
        let (fixed_csm, rec1) =
            recover_phonetic_terms("Fix the cast gated shadow maps shimmer please", None);
        assert!(fixed_csm.contains("Cascaded Shadow Maps"));
        assert!(!rec1.is_empty());

        let (fixed_pg, rec2) = recover_phonetic_terms("Store users in post grass Q L table", None);
        assert!(fixed_pg.contains("PostgreSQL"));
        assert!(!rec2.is_empty());

        let (fixed_nanite, rec3) = recover_phonetic_terms("Enable nano light virtualized mesh", None);
        assert!(fixed_nanite.contains("Nanite"));
        assert!(!rec3.is_empty());
    }
}
