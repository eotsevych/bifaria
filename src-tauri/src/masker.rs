//! Confidential text masking and replacement engine.
//!
//! Supports:
//! - Exact word matching (case-insensitive, ignoring register)
//! - Multi-word phrase matching
//! - Fuzzy percentage similarity matching (e.g. 90% match threshold)
//! - Custom replacements (e.g. "John -> [NAME]")
//! - Optional filters for emails, phone numbers, and credit cards

use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Individual masking or replacement rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaskRule {
    /// Target pattern or word to find.
    pub pattern: String,
    /// Replacement string. If empty, falls back to the default mask (e.g. "***").
    pub replacement: String,
}

/// Configuration for confidential text masking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskConfig {
    /// Whether masking is active.
    pub enabled: bool,
    /// Custom word and phrase rules.
    pub rules: Vec<MaskRule>,
    /// Match similarity threshold (50 to 100). 100 means exact match only.
    pub threshold: u32,
    /// Default mask token used when no specific replacement is given.
    pub default_mask: String,
    /// Automatically redact email addresses.
    pub mask_emails: bool,
    /// Automatically redact phone numbers.
    pub mask_phones: bool,
    /// Automatically redact credit card numbers.
    pub mask_cards: bool,
}

impl Default for MaskConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            rules: Vec::new(),
            threshold: 90,
            default_mask: "***".to_string(),
            mask_emails: false,
            mask_phones: false,
            mask_cards: false,
        }
    }
}

/// Computes the Levenshtein edit distance between two character sequences.
pub fn levenshtein_distance(s1: &str, s2: &str) -> usize {
    let s1_chars: Vec<char> = s1.chars().flat_map(|c| c.to_lowercase()).collect();
    let s2_chars: Vec<char> = s2.chars().flat_map(|c| c.to_lowercase()).collect();
    let len1 = s1_chars.len();
    let len2 = s2_chars.len();

    if len1 == 0 {
        return len2;
    }
    if len2 == 0 {
        return len1;
    }

    let mut dp = vec![vec![0; len2 + 1]; len1 + 1];

    for i in 0..=len1 {
        dp[i][0] = i;
    }
    for j in 0..=len2 {
        dp[0][j] = j;
    }

    for i in 1..=len1 {
        for j in 1..=len2 {
            let cost = if s1_chars[i - 1] == s2_chars[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }

    dp[len1][len2]
}

/// Computes the similarity percentage ratio between two strings (0.0 to 1.0).
pub fn similarity_ratio(s1: &str, s2: &str) -> f64 {
    let s1_lower: String = s1.chars().flat_map(|c| c.to_lowercase()).collect();
    let s2_lower: String = s2.chars().flat_map(|c| c.to_lowercase()).collect();

    if s1_lower == s2_lower {
        return 1.0;
    }

    let d = levenshtein_distance(&s1_lower, &s2_lower);
    let max_len = s1_lower.chars().count().max(s2_lower.chars().count());
    if max_len == 0 {
        return 1.0;
    }

    1.0 - (d as f64 / max_len as f64)
}

/// Parses a multiline or comma-delimited string into a list of [`MaskRule`] items.
///
/// Supported formats:
/// - `John -> [NAME]`
/// - `SecretKey = [REDACTED]`
/// - `Eugene` (defaults to default_mask)
pub fn parse_rules(input: &str, default_mask: &str) -> Vec<MaskRule> {
    let mut rules = Vec::new();

    for line in input.lines() {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') || trimmed_line.starts_with("//") {
            continue;
        }

        // Check if line has multiple comma-separated items without arrow syntax
        if !trimmed_line.contains("->") && !trimmed_line.contains('=') && trimmed_line.contains(',') {
            for part in trimmed_line.split(',') {
                let p = part.trim();
                if !p.is_empty() {
                    rules.push(MaskRule {
                        pattern: p.to_string(),
                        replacement: default_mask.to_string(),
                    });
                }
            }
            continue;
        }

        if let Some((pat, rep)) = trimmed_line.split_once("->") {
            let p = pat.trim();
            let r = rep.trim();
            if !p.is_empty() {
                rules.push(MaskRule {
                    pattern: p.to_string(),
                    replacement: if r.is_empty() { default_mask.to_string() } else { r.to_string() },
                });
            }
        } else if let Some((pat, rep)) = trimmed_line.split_once('=') {
            let p = pat.trim();
            let r = rep.trim();
            if !p.is_empty() {
                rules.push(MaskRule {
                    pattern: p.to_string(),
                    replacement: if r.is_empty() { default_mask.to_string() } else { r.to_string() },
                });
            }
        } else {
            rules.push(MaskRule {
                pattern: trimmed_line.to_string(),
                replacement: default_mask.to_string(),
            });
        }
    }

    rules
}

static EMAIL_REGEX: OnceLock<Regex> = OnceLock::new();
static CARD_REGEX: OnceLock<Regex> = OnceLock::new();
static PHONE_REGEX: OnceLock<Regex> = OnceLock::new();
static INTERNATIONAL_REGEX: OnceLock<Regex> = OnceLock::new();
static LOCAL_REGEX: OnceLock<Regex> = OnceLock::new();
static DATE_REGEX: OnceLock<Regex> = OnceLock::new();
static TOKEN_REGEX: OnceLock<Regex> = OnceLock::new();
static JOINED_REGEX: OnceLock<Regex> = OnceLock::new();

/// Apostrophes speech models and keyboards write for the same thing.
const APOSTROPHES: [char; 3] = ['\'', '’', 'ʼ'];

fn get_email_regex() -> &'static Regex {
    EMAIL_REGEX.get_or_init(|| {
        Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b").unwrap()
    })
}

/// 16 digits, or an Amex: 15 as 4-6-5.
fn get_card_regex() -> &'static Regex {
    CARD_REGEX.get_or_init(|| {
        Regex::new(r"\b(?:(?:\d{4}[ -]?){3}\d{4}|3[47]\d{2}[ -]?\d{6}[ -]?\d{5})\b").unwrap()
    })
}

/// US numbers.
fn get_phone_regex() -> &'static Regex {
    PHONE_REGEX.get_or_init(|| {
        Regex::new(r"(?:\+?\d{1,3}[-.\s]?)?\(?\d{3}\)?[-.\s]?\d{3}[-.\s]?\d{4}\b").unwrap()
    })
}

/// "+" and 8 to 15 digits.
fn get_international_regex() -> &'static Regex {
    INTERNATIONAL_REGEX.get_or_init(|| Regex::new(r"\+\(?\d(?:[ .()-]{0,2}\d){7,14}\b").unwrap())
}

/// A number starting with 0, written in groups; its digits are counted afterwards.
fn get_local_regex() -> &'static Regex {
    LOCAL_REGEX.get_or_init(|| Regex::new(r"(?:\(0\d{1,5}\)|\b0\d+)(?:[ .-]?\d+)*\b").unwrap())
}

fn get_date_regex() -> &'static Regex {
    DATE_REGEX.get_or_init(|| {
        Regex::new(r"\b(?:\d{1,2}[.-]\d{1,2}[.-](?:19|20)\d{2}|(?:19|20)\d{2}[.-]\d{1,2}[.-]\d{1,2})\b").unwrap()
    })
}

fn get_token_regex() -> &'static Regex {
    TOKEN_REGEX.get_or_init(|| {
        Regex::new(r"([\p{L}\p{N}_]+|[^\p{L}\p{N}_\s]+|\s+)").unwrap()
    })
}

/// Words joined by apostrophes or hyphens: "В'ячеслав", "Jean-Luc".
fn get_joined_regex() -> &'static Regex {
    JOINED_REGEX.get_or_init(|| Regex::new(r"[\p{L}\p{N}_]+(?:['’ʼ-][\p{L}\p{N}_]+)+").unwrap())
}

fn mask_local_phones(text: &str) -> String {
    get_local_regex()
        .replace_all(text, |c: &Captures| {
            let found = &c[0];
            let digits = found.chars().filter(char::is_ascii_digit).count();
            // Not the tail of a decimal ("3.05 ...").
            let mut before = text[..c.get(0).map_or(0, |m| m.start())].chars().rev();
            let decimal = matches!(before.next(), Some('.' | ',')) && before.next().is_some_and(|p| p.is_ascii_digit());
            if (9..=11).contains(&digits) && !decimal && !get_date_regex().is_match(found) {
                "[PHONE]".to_string()
            } else {
                found.to_string()
            }
        })
        .into_owned()
}

fn lower_plain_apostrophes(s: &str) -> String {
    let plain = |c| match c {
        c if APOSTROPHES.contains(&c) => '\'',
        'ς' => 'σ', // Greek's second small sigma
        c => c,
    };
    s.chars().map(plain).flat_map(char::to_lowercase).collect()
}

/// Stands in the text for a rule's replacement until every rule has run, so no rule matches what
/// another one wrote. Private-use characters: no speech model or keyboard writes them.
const FIRST_MARK: u32 = 0xF0000;

/// Puts `mark` in place of every whole-word occurrence of `pattern`, in any case.
fn replace_exact(text: &str, pattern: &str, mark: char) -> String {
    let pattern: String = pattern
        .chars()
        .map(|c| if APOSTROPHES.contains(&c) { "['’ʼ]".to_string() } else { regex::escape(&c.to_string()) })
        .collect();
    let Ok(re) = Regex::new(&format!("(?i){pattern}")) else { return text.to_string() };
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let (mut out, mut copied, mut at) = (String::new(), 0, 0);
    while let Some(found) = re.find_at(text, at) {
        if word(text[..found.start()].chars().next_back()) || word(text[found.end()..].chars().next()) {
            // Part of a longer word; a later match may overlap this one.
            at = found.start() + text[found.start()..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        out.push_str(&text[copied..found.start()]);
        out.push(mark);
        (copied, at) = (found.end(), found.end());
    }
    out.push_str(&text[copied..]);
    out
}

/// The mark of the first rule at least `threshold` percent like `word`.
fn fuzzy_mark(word: &str, rules: &[(char, &MaskRule)], threshold: f64) -> Option<char> {
    let word = lower_plain_apostrophes(word);
    let word_len = word.chars().count();
    rules.iter().find_map(|&(mark, rule)| {
        let pattern = lower_plain_apostrophes(&rule.pattern);
        let pattern_len = pattern.chars().count();
        // Short words would give false positives; very different lengths can't reach the threshold.
        let close = pattern_len >= 3 && word_len >= 3 && word_len.abs_diff(pattern_len) <= 3;
        (close && similarity_ratio(&word, &pattern) * 100.0 >= threshold).then_some(mark)
    })
}

/// Applies confidential masking and replacement to the given text according to config.
pub fn apply_masking(text: &str, config: &MaskConfig) -> String {
    if !config.enabled || text.is_empty() {
        return text.to_string();
    }

    let mut result = text.to_string();

    // 1. Built-in sensitive data masking
    if config.mask_cards {
        result = get_card_regex().replace_all(&result, "****-****-****-****").to_string();
    }
    if config.mask_emails {
        result = get_email_regex().replace_all(&result, "[EMAIL]").to_string();
    }
    if config.mask_phones {
        result = get_international_regex().replace_all(&result, "[PHONE]").to_string();
        result = mask_local_phones(&result);
        result = get_phone_regex().replace_all(&result, "[PHONE]").to_string();
    }

    // 2. Every rule as written, longest first
    let rules: Vec<(char, &MaskRule)> = (FIRST_MARK..).filter_map(char::from_u32).zip(&config.rules).collect();
    let mut longest_first = rules.clone();
    longest_first.sort_by_key(|(_, rule)| std::cmp::Reverse(rule.pattern.len()));
    // Building a search pattern is slow and every log line comes here: only for rules that can match.
    let lower = lower_plain_apostrophes(&result);
    for (mark, rule) in longest_first {
        if !rule.pattern.is_empty() && lower.contains(&lower_plain_apostrophes(&rule.pattern)) {
            result = replace_exact(&result, &rule.pattern, mark);
        }
    }

    // 3. Near misses of single-word rules (e.g. a name in another case ending)
    if config.threshold < 100 {
        let threshold = config.threshold.clamp(50, 100) as f64;
        let single: Vec<_> = rules.iter().copied().filter(|(_, r)| !r.pattern.contains(char::is_whitespace)).collect();
        let joined: Vec<_> =
            single.iter().copied().filter(|(_, r)| r.pattern.contains(|c| c == '-' || APOSTROPHES.contains(&c))).collect();
        for (regex, rules) in [(get_joined_regex(), joined), (get_token_regex(), single)] {
            if !rules.is_empty() {
                result = regex
                    .replace_all(&result, |c: &Captures| fuzzy_mark(&c[0], &rules, threshold).map_or(c[0].to_string(), String::from))
                    .into_owned();
            }
        }
    }

    // 4. The marks become the replacements, written as they are ("$CLIENT" stays "$CLIENT")
    let mut out = String::with_capacity(result.len());
    for c in result.chars() {
        match (c as u32).checked_sub(FIRST_MARK).and_then(|i| config.rules.get(i as usize)) {
            Some(rule) => out.push_str(&rule.replacement),
            None => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_similarity_ratio_calculation() {
        assert_eq!(similarity_ratio("hello", "hello"), 1.0);
        assert_eq!(similarity_ratio("Hello", "hello"), 1.0);
        assert_eq!(similarity_ratio("JOHN", "john"), 1.0);

        // 1 edit out of 10 = 90%
        let ratio_10 = similarity_ratio("projectone", "projectane");
        assert!((ratio_10 - 0.9).abs() < 0.01);

        // Cyrillic
        assert_eq!(similarity_ratio("Олександр", "олександр"), 1.0);
    }

    #[test]
    fn test_exact_word_masking_case_insensitive() {
        let config = MaskConfig {
            enabled: true,
            rules: vec![
                MaskRule {
                    pattern: "John".to_string(),
                    replacement: "[NAME]".to_string(),
                },
                MaskRule {
                    pattern: "SecretKey".to_string(),
                    replacement: "***".to_string(),
                },
            ],
            threshold: 100,
            default_mask: "***".to_string(),
            ..Default::default()
        };

        let input = "Hello john, your secretkey is active. JOHN confirmed.";
        let out = apply_masking(input, &config);
        assert_eq!(out, "Hello [NAME], your *** is active. [NAME] confirmed.");
    }

    #[test]
    fn test_fuzzy_matching_90_percent() {
        let config = MaskConfig {
            enabled: true,
            rules: vec![
                MaskRule {
                    pattern: "Alexander".to_string(),
                    replacement: "[REDACTED]".to_string(),
                },
                MaskRule {
                    pattern: "Confidential".to_string(),
                    replacement: "***".to_string(),
                },
            ],
            threshold: 90, // 90% threshold
            default_mask: "***".to_string(),
            ..Default::default()
        };

        // "Alexandr" has 8 chars, "Alexander" has 9 chars. Distance is 1. Similarity is 8/9 = 88.8% -> won't match at 90
        // "Alexanderr" has 10 chars, "Alexander" has 9 chars. Distance 1. Similarity = 9/10 = 90.0% -> matches at 90!
        let input1 = "Contact Alexanderr about the project.";
        let out1 = apply_masking(input1, &config);
        assert_eq!(out1, "Contact [REDACTED] about the project.");

        // "Confidentials" has 13 chars, distance 1 -> 12/13 = 92.3% -> matches at 90!
        let input2 = "This is Confidentials information.";
        let out2 = apply_masking(input2, &config);
        assert_eq!(out2, "This is *** information.");
    }

    #[test]
    fn test_fuzzy_rejection_below_threshold() {
        let config = MaskConfig {
            enabled: true,
            rules: vec![MaskRule {
                pattern: "Apple".to_string(),
                replacement: "***".to_string(),
            }],
            threshold: 90,
            default_mask: "***".to_string(),
            ..Default::default()
        };

        // "Apply" vs "Apple": 1 char diff in 5 chars = 80% similarity -> below 90% -> should NOT match
        let input = "Please apply today.";
        let out = apply_masking(input, &config);
        assert_eq!(out, "Please apply today.");
    }

    #[test]
    fn test_multi_word_phrase_masking() {
        let config = MaskConfig {
            enabled: true,
            rules: vec![MaskRule {
                pattern: "Secret Project Alpha".to_string(),
                replacement: "[PROJECT]".to_string(),
            }],
            threshold: 100,
            default_mask: "***".to_string(),
            ..Default::default()
        };

        let input = "We are discussing secret project alpha with stakeholders.";
        let out = apply_masking(input, &config);
        assert_eq!(out, "We are discussing [PROJECT] with stakeholders.");
    }

    #[test]
    fn test_parse_rules() {
        let input = "John -> [NAME]\nAlex\nEugene = [DEV]\nSecret1, Secret2";
        let rules = parse_rules(input, "***");
        assert_eq!(rules.len(), 5);
        assert_eq!(rules[0].pattern, "John");
        assert_eq!(rules[0].replacement, "[NAME]");
        assert_eq!(rules[1].pattern, "Alex");
        assert_eq!(rules[1].replacement, "***");
        assert_eq!(rules[2].pattern, "Eugene");
        assert_eq!(rules[2].replacement, "[DEV]");
        assert_eq!(rules[3].pattern, "Secret1");
        assert_eq!(rules[4].pattern, "Secret2");
    }

    #[test]
    fn test_cyrillic_masking() {
        let config = MaskConfig {
            enabled: true,
            rules: vec![
                MaskRule {
                    pattern: "Євген".to_string(),
                    replacement: "[ІМ'Я]".to_string(),
                },
                MaskRule {
                    pattern: "Секрет".to_string(),
                    replacement: "***".to_string(),
                },
            ],
            threshold: 90,
            default_mask: "***".to_string(),
            ..Default::default()
        };

        let input = "Привіт, євген! Це великий секрет?";
        let out = apply_masking(input, &config);
        assert_eq!(out, "Привіт, [ІМ'Я]! Це великий ***?");
    }

    #[test]
    fn test_sensitive_patterns() {
        let config = MaskConfig {
            enabled: true,
            rules: vec![],
            threshold: 100,
            default_mask: "***".to_string(),
            mask_emails: true,
            mask_phones: true,
            mask_cards: true,
        };

        let input = "Email me at dev@example.com or call 555-123-4567. Card: 4111-2222-3333-4444.";
        let out = apply_masking(input, &config);
        assert_eq!(
            out,
            "Email me at [EMAIL] or call [PHONE]. Card: ****-****-****-****."
        );
    }

    #[test]
    fn names_with_punctuation_and_literal_replacements() {
        let config = MaskConfig {
            enabled: true,
            rules: parse_rules("O'Brien\nВ'ячеслав\nJean-Luc\nAcme Inc.\nAT&T\nJohn Doe -> $CLIENT", "***"),
            ..Default::default()
        };
        for (said, masked) in [
            ("Ask O'Brien and O’Brien.", "Ask *** and ***."),
            ("В'ячеслав тут, а В’ячеславу пиши.", "*** тут, а *** пиши."),
            ("Jean-Luc's desk", "***'s desk"),
            ("We bill Acme Inc. monthly", "We bill *** monthly"),
            ("Call AT&T today", "Call *** today"),
            ("Email John Doe now", "Email $CLIENT now"),
        ] {
            assert_eq!(apply_masking(said, &config), masked);
        }
    }

    #[test]
    fn no_rule_matches_what_another_wrote() {
        let config = |rules| MaskConfig { enabled: true, rules: parse_rules(rules, "***"), ..Default::default() };
        assert_eq!(apply_masking("Acme's plan, acme.", &config("Acme -> [ACME]")), "[ACME]'s plan, [ACME].");
        assert_eq!(apply_masking("Anna met Boris", &config("Anna -> Boris\nBoris -> Carl")), "Boris met Carl");
    }

    #[test]
    fn phones_and_amex_are_masked_and_dates_are_not() {
        let config = MaskConfig { enabled: true, mask_phones: true, mask_cards: true, ..Default::default() };
        for number in [
            "+380 67 123 45 67",
            "067 123 45 67",
            "+48 601 234 567",
            "+44 20 7946 0958",
            "+49 30 901820",
        ] {
            assert_eq!(apply_masking(&format!("Call {number} today."), &config), "Call [PHONE] today.");
        }
        assert_eq!(apply_masking("Card 3782 822463 10005.", &config), "Card ****-****-****-****.");
        for text in ["Due 01-02-2026.", "Due 2026-12-23.", "On 01-02-2026 10 people came."] {
            assert_eq!(apply_masking(text, &config), text);
        }
    }
}
