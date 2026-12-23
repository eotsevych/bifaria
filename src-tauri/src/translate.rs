use serde_json::json;
use std::collections::HashSet;

/// Every language Bifaria knows: its code (Whisper's), English name, and other spellings.
const LANGUAGES: &[(&str, &str, &[&str])] = &[
    ("en", "english", &["us", "англійська"]),
    ("uk", "ukrainian", &["ua", "українська", "укр"]),
    ("ru", "russian", &["російська", "русский"]),
    ("de", "german", &["deutsch", "німецька"]),
    ("es", "spanish", &["іспанська"]),
    ("fr", "french", &["французька"]),
    ("pl", "polish", &["польська"]),
    ("ja", "japanese", &["японська"]),
    ("it", "italian", &[]),
    ("zh", "chinese", &[]),
    ("pt", "portuguese", &[]),
    ("ko", "korean", &[]),
    ("nl", "dutch", &[]),
    ("tr", "turkish", &[]),
    ("ar", "arabic", &[]),
    ("hi", "hindi", &[]),
    ("th", "thai", &[]),
    ("vi", "vietnamese", &[]),
    ("id", "indonesian", &[]),
    ("sv", "swedish", &[]),
    ("da", "danish", &[]),
    ("fi", "finnish", &[]),
    ("he", "hebrew", &[]),
    ("ms", "malay", &[]),
    ("no", "norwegian", &["nb"]),
];

/// Those written in Latin letters.
const LATIN_LANGUAGES: &[&str] = &[
    "english", "german", "spanish", "french", "polish", "italian", "portuguese", "dutch", "turkish",
    "vietnamese", "indonesian", "swedish", "danish", "finnish", "malay", "norwegian",
];

/// The table's (code, name) for a code, name or alias, in any case.
pub fn find_language(name: &str) -> Option<(&'static str, &'static str)> {
    let n = name.trim().to_lowercase();
    LANGUAGES
        .iter()
        .find(|(code, lang, aliases)| n == *code || n == *lang || aliases.contains(&n.as_str()))
        .map(|&(code, lang, _)| (code, lang))
}

pub fn normalize_lang(name: &str) -> String {
    let n = name.trim().to_lowercase();
    match n.as_str() {
        "none" | "no translation" | "no_translation" | "no-translation" | "off" | "disabled" => {
            "none".to_string()
        }
        _ => find_language(&n).map_or(n, |(_, lang)| lang.to_string()),
    }
}

pub fn format_lang_name(name: &str) -> String {
    let norm = normalize_lang(name);
    if norm == "unknown" {
        return "Auto".to_string();
    }
    let mut c = norm.chars();
    match c.next() {
        None => "Auto".to_string(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

/// Common words that belong to one of these languages only: a word is in one list, and words
/// another of them also has ("in", "is", "we", "um", "er"...) are left out.
const COMMON_WORDS: &[(&str, &str)] = &[
    ("english", "the this that these those you your they them their its he she his him our what which who where when why how \
        are were been being has had does did would could should must not and but with from about there here then than because \
        some any something anything everything nothing think know need like look make take get got going say said tell give \
        find work please thanks thank hello okay yes good morning tomorrow yesterday now very much many more most other another \
        people time year day great really right thing things it if call only after before again every each both without \
        ready use help write read talk speak start stop open check lot two three whole amazing add create remove change move \
        delete new old tonight month into through while during since might went came made done wrong sure maybe first next \
        too few same better up down out off home way buy hear remind didn doesn isn wasn"),
    ("german", "ich und ist nicht ein eine einen einem einer mit von zu auch auf aber noch wie wir sie ihr mir mich dich uns \
        habe haben sind kein keine heute gestern leider zeit nach bei wenn weil dass kann können muss soll möchte bitte danke \
        sehr schon jetzt dann denn für über wann warum wo uhr hause essen krank denke kommt geht gibt vielleicht immer wieder \
        etwas nichts alles mehr oder zum zur ins doch sich treffen bahnhof beim vom hatte wird wurde \
        diese dieser dieses mein meine dein ihre unser gut neue neuen"),
    ("french", "je nous vous ils elle elles les une pour dans avec bonjour merci salut oui très voudrais veux peux suis êtes \
        sommes avons avez ont réserver soir aujourd hui demain beaucoup aussi ça cette ces mon chez pourquoi quand comment où \
        être avoir fait faire temps toujours alors parce peu quelque est vie sont était faut ici rien tout tous donc leur cet \
        au aux chaque nouveau nouvelle avait"),
    ("spanish", "hola llamo gracias pero cómo qué dónde cuándo usted ustedes nosotros ellos ella yo muy bueno buenos días \
        también ahora hoy mañana ayer quiero puedo tengo tiene soy estoy el los hacer algo eso esto aquí donde quién mucho sí las reunión hay más así hasta puede puedes hace cuando siempre fue \
        nuestro nuestra necesito nuevo nueva después"),
    ("italian", "ciao sono è che gli della questo questa anche più grazie buongiorno buonasera oggi domani ieri stai hai \
        abbiamo hanno voglio molto bene perché allora ancora nel sul lei io noi voi loro tutto niente prego scusa vorrei andare dove dello dei degli delle allo nella nello dalla \
        sta fatto essere puoi andiamo adesso dopo"),
    ("portuguese", "olá você vocês obrigado obrigada não sim eu tudo bem uma é muito também agora hoje amanhã ontem estou \
        quero tenho isso isto aqui então nós ele ela dos em meu minha seu fazer vou dia bom boa noite carro filho"),
    ("dutch", "ik het een niet dat wat hoe waar wanneer waarom gaat vandaag gisteren hoi dank goed jij wij zij hij zijn \
        heeft hebben heb moet wil maar ook nog voor naar bij aan uit deze probleem mijn jouw ons graag alstublieft geen veel \
        heel natuurlijk omdat"),
    ("polish", "nie jest się że dzień dobry cześć dziękuję proszę jak czy dla jestem mam masz będę będzie dzisiaj dziś jutro \
        wczoraj bardzo może teraz tutaj gdzie kiedy dlaczego chcę mogę muszę lub tylko jeszcze już przez przy tego tym był była było są od \
        więc nasz moje mój trzeba można"),
    ("swedish", "och jag är inte att ett för hur mår idag tack mycket också jättebra ni hon oss vad när varför här där ska \
        vill måste från mötet imorgon igår bra snälla någon något lite"),
    ("danish", "jeg ikke hvad hvor hvordan hvorfor hvornår af til og blive bliver noget nogen meget også goddag farvel \
        undskyld vil skal må kunne være været mange lidt dejlig selv fra hende"),
];

/// How much of the text points to each Latin-script language: its common words, and letters that
/// give it away.
fn latin_scores(clean: &str) -> Vec<(&'static str, usize)> {
    let words: HashSet<&str> = clean.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let has = |letters: &str| clean.chars().any(|c| letters.contains(c));
    COMMON_WORDS
        .iter()
        .map(|&(lang, list)| {
            let mut score = list.split_whitespace().filter(|w| words.contains(w)).count();
            score += match lang {
                // Swedish, Finnish and Turkish use ä ö ü too, so those only add a little.
                "german" => 2 * has("ß") as usize + has("äöü") as usize,
                "spanish" => 2 * has("ñ¿¡") as usize,
                // Not ó or ć: Spanish, Portuguese and others have them.
                "polish" => 2 * has("ąęłńśźż") as usize,
                _ => 0,
            };
            (lang, score)
        })
        .collect()
}

fn is_latin_letter(c: char) -> bool {
    c.is_alphabetic() && (c < '\u{0250}' || ('\u{1E00}'..='\u{1EFF}').contains(&c))
}

/// Mostly Latin letters.
pub fn is_latin_text(text: &str) -> bool {
    let latin = text.chars().filter(|&c| is_latin_letter(c)).count();
    latin > 0 && 2 * latin >= text.chars().filter(|c| c.is_alphabetic()).count()
}

/// The language to act on: the model's answer when it gives one, else a guess from the text,
/// else the spoken-language setting if it fits the script; "unknown" otherwise.
pub fn effective_language(model_lang: &str, text: &str, source_lang: &str) -> String {
    let model = normalize_lang(model_lang);
    if !matches!(model.as_str(), "" | "auto" | "unknown") {
        // Ukrainian and Russian are the usual confusion: the text's own letters win.
        if model == "ukrainian" || model == "russian" {
            let guess = detect_text_language(text);
            if guess == "ukrainian" || guess == "russian" {
                return guess;
            }
        }
        return model;
    }
    let guess = detect_text_language(text);
    let source = normalize_lang(source_lang);
    if LATIN_LANGUAGES.contains(&source.as_str()) && is_latin_text(text) {
        let scores = latin_scores(&text.to_lowercase());
        let score = |lang: &str| scores.iter().find(|(l, _)| *l == lang).map_or(0, |s| s.1);
        if guess == "unknown" || score(&source) >= score(&guess) {
            return source;
        }
    }
    guess
}

pub fn detect_text_language(text: &str) -> String {
    let clean = text.to_lowercase();

    // Fast path: uniquely Ukrainian vs uniquely Russian glyphs — biggest confusion source.
    // Order matters: check uk-specific first so "ї/є/ґ/і" beats ru "ы/э/ъ/ё" on mixed strings.
    let has_uk_specific = clean.chars().any(|c| matches!(c, 'ї' | 'є' | 'ґ' | 'і'));
    let has_ru_specific = clean.chars().any(|c| matches!(c, 'ы' | 'э' | 'ъ' | 'ё'));
    if has_uk_specific && !has_ru_specific {
        return "ukrainian".to_string();
    }
    if has_ru_specific && !has_uk_specific {
        return "russian".to_string();
    }
    if clean.chars().any(|c| "іїєґ".contains(c)) {
        return "ukrainian".to_string();
    }
    if clean.chars().any(|c| "ыэъё".contains(c)) {
        return "russian".to_string();
    }
    let words: HashSet<&str> = clean
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();

    // Expanded Ukrainian lexicon — includes high-frequency particles that survive bad ASR
    let uk_words: HashSet<&str> = [
        "і", "в", "на", "не", "що", "я", "з", "до", "по", "як", "це", "ти", "ми", "та", "ще",
        "би", "хотів", "але", "щоб", "для", "його", "так", "вони", "тут", "мене", "тебе",
        "було", "добре", "взагалі", "мов", "потрібно", "є", "їх", "її", "моя", "твоя", "наш",
        "будь", "ласка", "дуже", "дякую", "привіт", "так", "ні", "коли", "де", "чому", "хто",
        "зараз", "сьогодні", "вчора", "завтра", "років", "раз", "будь-який",
    ]
    .iter()
    .cloned()
    .collect();

    let ru_words: HashSet<&str> = [
        "и", "в", "не", "на", "что", "с", "по", "как", "это", "он", "к", "но", "они", "мы",
        "вы", "еще", "бы", "хотел", "было", "хорошо", "вообще", "которые", "нужно", "есть",
        "их", "её", "мой", "твой", "наш", "пожалуйста", "спасибо", "привет", "когда", "где",
        "почему", "кто", "сейчас", "сегодня", "вчера", "завтра", "лет", "раз",
    ]
    .iter()
    .cloned()
    .collect();

    let uk_score = words.intersection(&uk_words).count();
    let ru_score = words.intersection(&ru_words).count();

    let cyrillic_chars = text.chars().filter(|c| ('\u{0400}'..='\u{04FF}').contains(c)).count();
    let latin_chars = text.chars().filter(|&c| is_latin_letter(c)).count();

    if cyrillic_chars > latin_chars {
        if uk_score > ru_score {
            return "ukrainian".to_string();
        }
        if ru_score > uk_score {
            return "russian".to_string();
        }
        // Tie-break: uk-specific glyphs already returned above; remaining tie favors the
        // script majority without guessing — keep as ukrainian when both scores zero but
        // cyrillic dominates and ru-specific already ruled out (already returned).
        if uk_score == 0 && ru_score == 0 && cyrillic_chars > 0 {
            // Last resort: look at character-level n-gram-ish signal — count "о"/"а" vs nothing
            // Better than flipping to russian by default on short Ukrainian phrases.
            return "ukrainian".to_string();
        }
        if uk_score >= ru_score {
            return "ukrainian".to_string();
        }
        return "russian".to_string();
    }

    if latin_chars > 0 {
        let scores = latin_scores(&clean);
        let best = scores.iter().map(|s| s.1).max().unwrap_or(0);
        let mut leaders = scores.iter().filter(|s| s.1 == best);
        if let (true, Some(&(lang, _)), None) = (best > 0, leaders.next(), leaders.next()) {
            return lang.to_string();
        }
    }

    "unknown".to_string()
}

/// Instant local skip check (0.0001s, 0 network calls).
///
/// Rules:
/// - If target language is "none" or empty -> skip.
/// - If detected language matches target language -> skip (already in target language).
/// - If source language is configured as a specific language (not "auto"):
///   Only translate when detected language matches the configured source language!
///   If the user speaks any other language, skip translation.
/// - If source language is "auto":
///   Translate whenever detected language does not match target language.
pub fn should_skip(text: &str, whisper_lang: &str, source_lang: &str, target_lang: &str) -> bool {
    let target_norm = normalize_lang(target_lang);
    if target_norm == "none" || target_norm.is_empty() {
        return true;
    }

    let detected = effective_language(whisper_lang, text, source_lang);

    if detected == "unknown" {
        let source_norm = normalize_lang(source_lang);
        if source_norm != "auto" && source_norm != "unknown" && !source_norm.is_empty() {
            return true;
        }
        // Short English often has no telling word ("Call Anna."): don't send it for translation.
        return target_norm == "english" && is_latin_text(text);
    }

    // Already in target language
    if detected == target_norm {
        return true;
    }

    let source_norm = normalize_lang(source_lang);
    if source_norm != "auto" && source_norm != "unknown" && !source_norm.is_empty() {
        // User configured a specific spoken language (e.g. Ukrainian).
        // Translation only launches when the detected language matches this spoken language.
        if detected != source_norm {
            return true;
        }
    }

    false
}

/// Checks whether a detected language or the recognized text matches an excluded language.
pub fn is_language_excluded(detected_lang: &str, text: &str, excluded_languages: &str) -> bool {
    let excluded_items: Vec<String> = excluded_languages
        .split(|c| c == ',' || c == ';' || c == '|' || c == '\n')
        .map(|s| normalize_lang(s.trim()))
        .filter(|s| !s.is_empty() && s != "none" && s != "auto")
        .collect();

    if excluded_items.is_empty() {
        return false;
    }

    let norm_detected = normalize_lang(detected_lang);
    if excluded_items.contains(&norm_detected) {
        return true;
    }

    let text_lang = detect_text_language(text);
    if excluded_items.contains(&text_lang) {
        return true;
    }

    // Explicit check for Russian-specific glyphs if Russian is in excluded list
    if excluded_items.contains(&"russian".to_string()) {
        let clean = text.to_lowercase();
        let has_ru_glyphs = clean.chars().any(|c| matches!(c, 'ы' | 'э' | 'ъ' | 'ё'));
        let has_uk_glyphs = clean.chars().any(|c| matches!(c, 'ї' | 'є' | 'ґ' | 'і'));
        if has_ru_glyphs && !has_uk_glyphs {
            return true;
        }
    }

    false
}

/// Picks the best candidate language to re-run transcription with when an excluded language is detected.
pub fn get_fallback_language_for_excluded(
    source_lang: &str,
    target_lang: &str,
    text: &str,
    excluded_languages: &str,
) -> String {
    let source_norm = normalize_lang(source_lang);
    let excluded_items: Vec<String> = excluded_languages
        .split(|c| c == ',' || c == ';' || c == '|' || c == '\n')
        .map(|s| normalize_lang(s.trim()))
        .filter(|s| !s.is_empty())
        .collect();

    // 1. If user configured a specific spoken language (e.g. Ukrainian), use it!
    if source_norm != "auto" && source_norm != "unknown" && !excluded_items.contains(&source_norm) {
        return source_norm;
    }

    // 2. If the text has Cyrillic characters and Russian was excluded, the natural intended language is Ukrainian
    let cyrillic_count = text.chars().filter(|c| ('\u{0400}'..='\u{04FF}').contains(c)).count();
    let latin_count = text.chars().filter(|c| c.is_ascii_alphabetic()).count();

    if cyrillic_count > latin_count {
        if !excluded_items.contains(&"ukrainian".to_string()) {
            return "ukrainian".to_string();
        }
    }

    // 3. If target language is non-empty and not excluded, check it
    let target_norm = normalize_lang(target_lang);
    if target_norm != "none" && target_norm != "unknown" && !excluded_items.contains(&target_norm) {
        return target_norm;
    }

    // 4. Default to English or Ukrainian
    if !excluded_items.contains(&"english".to_string()) {
        "english".to_string()
    } else {
        "ukrainian".to_string()
    }
}

/// Renders a translation prompt using template tags like {text}, {source_lang}, and {target_lang}.
pub fn render_prompt_template(
    template: &str,
    text: &str,
    source_lang: &str,
    target_lang: &str,
) -> String {
    let default_tmpl = "You are a strict translation engine. Translate the following text from {source_lang} to {target_lang}. Do not refuse. Do not explain. Do not add conversational text or notes. Output ONLY the exact translation using the native alphabet:\n\n{text}";
    let tmpl = if template.trim().is_empty() {
        default_tmpl
    } else {
        template.trim()
    };

    let s_lang = if source_lang.trim().is_empty() || source_lang.eq_ignore_ascii_case("auto") {
        "the detected spoken language"
    } else {
        source_lang.trim()
    };

    let t_lang = if target_lang.trim().is_empty() {
        "English"
    } else {
        target_lang.trim()
    };

    let mut rendered = tmpl
        .replace("{source_lang}", s_lang)
        .replace("{{source_lang}}", s_lang)
        .replace("{spoken_lang}", s_lang)
        .replace("{{spoken_lang}}", s_lang)
        .replace("{target_lang}", t_lang)
        .replace("{{target_lang}}", t_lang);

    if rendered.contains("{text}") || rendered.contains("{{text}}") || rendered.contains("{{input}}") {
        rendered = rendered
            .replace("{text}", text)
            .replace("{{text}}", text)
            .replace("{{input}}", text);
    } else {
        rendered.push_str("\n\nText:\n");
        rendered.push_str(text);
    }

    rendered
}

/// Translates text with an LLM behind a chat-completions endpoint (Ollama, LM Studio, or a server you run)
pub async fn translate_with_openai_compatible(
    text: &str,
    endpoint_url: &str,
    api_key: &str,
    source_lang: &str,
    target_lang: &str,
    model: &str,
    prompt_template: &str,
) -> Result<String, String> {
    let mut url = endpoint_url.trim().to_string();
    if url.is_empty() {
        return Err("Translation endpoint URL is missing. Add URL in Bifaria settings.".to_string());
    }

    // Normalize URL
    if url.ends_with('/') {
        url.pop();
    }
    if !url.ends_with("/chat/completions") {
        if url.ends_with("/v1") {
            url.push_str("/chat/completions");
        } else {
            url.push_str("/v1/chat/completions");
        }
    }

    let prompt = render_prompt_template(prompt_template, text, source_lang, target_lang);
    let model_name = if model.trim().is_empty() {
        "llama3.2"
    } else {
        model.trim()
    };

    let payload = json!({
        "model": model_name,
        "messages": [
            { "role": "user", "content": prompt }
        ],
        "temperature": 0.1
    });

    let client = reqwest::Client::new();
    let mut req = client.post(&url).header("Content-Type", "application/json");

    if !api_key.trim().is_empty() {
        let key = api_key.trim();
        let auth_val = if key.to_lowercase().starts_with("bearer ") {
            key.to_string()
        } else {
            format!("Bearer {}", key)
        };
        req = req.header("Authorization", auth_val);
    }

    let resp = req
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Translation request failed: {}", e))?;

    let status = resp.status();
    let resp_bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read translation response: {}", e))?;

    let resp_val: serde_json::Value = serde_json::from_slice(&resp_bytes)
        .map_err(|e| format!("Invalid JSON from translation provider: {}", e))?;

    if !status.is_success() {
        let err_msg = resp_val
            .get("error")
            .and_then(|e| {
                if let Some(msg) = e.get("message").and_then(|m| m.as_str()) {
                    Some(msg)
                } else {
                    e.as_str()
                }
            })
            .unwrap_or("Unknown translation API error");
        return Err(format!("Translation HTTP Error {}: {}", status.as_u16(), err_msg));
    }

    let mut translated = String::new();
    if let Some(choices) = resp_val.get("choices").and_then(|c| c.as_array()) {
        if let Some(first) = choices.first() {
            if let Some(content) = first
                .get("message")
                .and_then(|m| m.get("content"))
                .and_then(|c| c.as_str())
            {
                translated = content.trim().to_string();
            }
        }
    }

    // Strip leading and trailing quotes if wrapped
    if (translated.starts_with('"') && translated.ends_with('"'))
        || (translated.starts_with('\'') && translated.ends_with('\''))
    {
        if translated.len() >= 2 {
            translated = translated[1..translated.len() - 1].trim().to_string();
        }
    }

    if translated.is_empty() {
        Err("Translation provider returned an empty response".to_string())
    } else {
        Ok(translated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_lang() {
        assert_eq!(normalize_lang("No Translation"), "none");
        assert_eq!(normalize_lang("none"), "none");
        assert_eq!(normalize_lang("no_translation"), "none");
        assert_eq!(normalize_lang("no-translation"), "none");
        assert_eq!(normalize_lang("off"), "none");
        assert_eq!(normalize_lang("disabled"), "none");
        assert_eq!(normalize_lang("English"), "english");
        assert_eq!(normalize_lang("UK"), "ukrainian");
    }

    #[test]
    fn test_should_skip() {
        // When target is No Translation, should always skip
        assert!(should_skip("Привіт світ", "uk", "Auto", "No Translation"));
        assert!(should_skip("Hello world", "en", "Auto", "none"));

        // When detected equals target, should skip
        assert!(should_skip("Hello world", "en", "Auto", "English"));
        assert!(should_skip("Hello world", "en", "Ukrainian", "English"));

        // User case: Spoken is configured as Ukrainian, Target is English:
        // 1. Spoken matches configured source (Ukrainian) -> Do NOT skip (translate to English!)
        assert!(!should_skip("Привіт світ", "uk", "Ukrainian", "English"));
        assert!(!should_skip("Привіт світ", "auto", "Ukrainian", "English"));

        // 2. User speaks Italian, but configured spoken is Ukrainian -> SKIP!
        assert!(should_skip("Ciao mondo come stai", "it", "Ukrainian", "English"));

        // 3. User speaks English, but configured spoken is Ukrainian -> SKIP!
        assert!(should_skip("Hello world how are you", "en", "Ukrainian", "English"));

        // 4. User speaks German, but configured spoken is Ukrainian -> SKIP!
        assert!(should_skip("Guten Tag wie geht es dir", "de", "Ukrainian", "English"));

        // Auto mode:
        // When source is Auto and detected != target -> Translate!
        assert!(!should_skip("Привіт світ", "uk", "Auto", "English"));
        assert!(!should_skip("Ciao mondo", "it", "Auto", "English"));
        // When source is Auto and detected == target -> Skip!
        assert!(should_skip("Hello world", "en", "Auto", "English"));
    }

    #[test]
    fn test_detect_text_language() {
        assert_eq!(detect_text_language("цікаво що ти знаєш про систему тривоги в Україні"), "ukrainian");
        assert_eq!(detect_text_language("Привіт! Як твої справи?"), "ukrainian");
        assert_eq!(detect_text_language("Hello world, this is an English sentence."), "english");
        assert_eq!(detect_text_language("Привет, это русский текст."), "russian");
    }

    #[test]
    fn test_is_language_excluded() {
        // Excluded by detected_lang code or name
        assert!(is_language_excluded("ru", "нейтральний текст", "Russian"));
        assert!(is_language_excluded("russian", "нейтральний текст", "ru, pl"));

        // Excluded by Russian-specific characters
        assert!(is_language_excluded("auto", "Привет, это было очень интересно", "Russian"));
        assert!(is_language_excluded("unknown", "слово с буквой ы", "Russian"));

        // NOT excluded when speech is Ukrainian
        assert!(!is_language_excluded("uk", "Привіт як справи", "Russian"));
        assert!(!is_language_excluded("ukrainian", "Цікаво що ти знаєш про систему", "Russian"));
        assert!(!is_language_excluded("en", "Hello world", "Russian"));

        // Empty exclusions list
        assert!(!is_language_excluded("ru", "Привет", ""));
    }

    #[test]
    fn test_get_fallback_language_for_excluded() {
        // Configured source language should be preserved if not excluded
        assert_eq!(
            get_fallback_language_for_excluded("Ukrainian", "English", "текст", "Russian"),
            "ukrainian"
        );

        // Auto source: Cyrillic text with Russian excluded resolves to Ukrainian
        assert_eq!(
            get_fallback_language_for_excluded("Auto", "English", "какой-то текст", "Russian"),
            "ukrainian"
        );

        // Auto source: Latin text resolves to English or target
        assert_eq!(
            get_fallback_language_for_excluded("Auto", "Spanish", "hello world", "Russian"),
            "spanish"
        );
    }

    #[test]
    fn test_render_prompt_template() {
        // Custom template with placeholders
        let custom = "Translate {text} from {source_lang} to {target_lang} politely.";
        let res = render_prompt_template(custom, "Hello", "English", "Spanish");
        assert_eq!(res, "Translate Hello from English to Spanish politely.");

        // Default template when empty
        let empty_res = render_prompt_template("", "Test speech", "Auto", "German");
        assert!(empty_res.contains("Translate the following text from the detected spoken language to German"));
        assert!(empty_res.contains("Test speech"));
    }

    #[test]
    fn each_common_word_belongs_to_one_language() {
        let mut seen = std::collections::HashMap::new();
        for (lang, list) in COMMON_WORDS {
            for word in list.split_whitespace() {
                assert_eq!(seen.insert(word, lang), None, "{word} is listed twice");
            }
        }
    }

    #[test]
    fn automatic_mode_translates_what_is_not_english() {
        for (text, spoken) in [
            ("Bonjour, je voudrais réserver une table pour ce soir.", "French"),
            ("Ich habe heute leider keine Zeit.", "German"),
            ("Ciao, come stai oggi?", "Italian"),
            ("Olá, tudo bem com você?", "Portuguese"),
            ("Hoi, hoe gaat het vandaag?", "Dutch"),
            ("Hej, hur mår du idag?", "Swedish"),
            ("Hola, me llamo Juan y vivo en Madrid.", "Spanish"),
            ("¿Cómo estás?", "Spanish"),
        ] {
            for spoken in [spoken, "Auto"] {
                let lang = effective_language("auto", text, spoken);
                assert!(!should_skip(text, &lang, spoken, "English"), "{text} ({spoken}) was taken for {lang}");
            }
        }
        for (code, spoken) in [("it", "Italian"), ("pt", "Portuguese"), ("zh", "Chinese"), ("tr", "Turkish"), ("nl", "Dutch")] {
            assert!(!should_skip("x", code, spoken, "English"), "{code}");
        }
        assert!(should_skip("Ciao, come stai oggi?", "auto", "Auto", "Italian"));
        assert!(should_skip("Call Anna.", "auto", "Auto", "English"));
        assert!(should_skip("Call Anna.", "auto", "Ukrainian", "English"));
        assert!(should_skip("Anna Karenina.", "auto", "Auto", "English"));
        assert_eq!(effective_language("auto", "Anna Karenina.", "Auto"), "unknown");
        assert_eq!(effective_language("auto", "Anna Karenina.", "French"), "french");
        assert_eq!(effective_language("auto", "I want to send this email to the whole team.", "Auto"), "english");
    }
}
