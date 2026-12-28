use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

const TSV_EN: &str = include_str!("../../../i18n/en.tsv");
const TSV_DE: &str = include_str!("../../../i18n/de.tsv");
const TSV_FR: &str = include_str!("../../../i18n/fr.tsv");
const TSV_ES: &str = include_str!("../../../i18n/es.tsv");
const TSV_JA: &str = include_str!("../../../i18n/ja.tsv");
const TSV_KO: &str = include_str!("../../../i18n/ko.tsv");
const TSV_ZH: &str = include_str!("../../../i18n/zh.tsv");
const TSV_EN_XA: &str = include_str!("../../../i18n/en-XA.tsv");
const TSV_AR_XB: &str = include_str!("../../../i18n/ar-XB.tsv");

struct Catalogs {
    en: HashMap<String, String>,
    de: HashMap<String, String>,
    fr: HashMap<String, String>,
    es: HashMap<String, String>,
    ja: HashMap<String, String>,
    ko: HashMap<String, String>,
    zh: HashMap<String, String>,
    en_xa: HashMap<String, String>,
    ar_xb: HashMap<String, String>,
}

static CATALOGS: OnceLock<Catalogs> = OnceLock::new();

thread_local! {
    static ACTIVE_LOCALE: RefCell<String> = RefCell::new("en".to_string());
}

fn unescape(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse_tsv(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = line.split('\t');
        let Some(c0) = parts.next() else { continue };
        let Some(c1) = parts.next() else { continue };
        if c0.starts_with('@') {
            if let Some(c2) = parts.next() {
                map.insert(c1.to_string(), unescape(c2));
            }
        } else if let Some(c2) = parts.next() {
            map.insert(unescape(c1), unescape(c2));
        } else {
            map.insert(unescape(c0), unescape(c1));
        }
    }
    map
}

fn catalogs() -> &'static Catalogs {
    CATALOGS.get_or_init(|| Catalogs {
        en: parse_tsv(TSV_EN),
        de: parse_tsv(TSV_DE),
        fr: parse_tsv(TSV_FR),
        es: parse_tsv(TSV_ES),
        ja: parse_tsv(TSV_JA),
        ko: parse_tsv(TSV_KO),
        zh: parse_tsv(TSV_ZH),
        en_xa: parse_tsv(TSV_EN_XA),
        ar_xb: parse_tsv(TSV_AR_XB),
    })
}

fn map_for(code: &str) -> &'static HashMap<String, String> {
    let cats = catalogs();
    match code.trim().to_ascii_lowercase().as_str() {
        "de" => &cats.de,
        "fr" => &cats.fr,
        "es" => &cats.es,
        "ja" | "jp" => &cats.ja,
        "ko" | "kr" => &cats.ko,
        "zh" | "cn" => &cats.zh,
        "en-xa" => &cats.en_xa,
        "ar-xb" => &cats.ar_xb,
        _ => &cats.en,
    }
}

/// Set the active UI locale for the current frame.
pub fn set_active(code: &str) {
    ACTIVE_LOCALE.with(|cell| {
        let mut cur = cell.borrow_mut();
        if cur.as_str() != code {
            cur.clear();
            cur.push_str(code);
        }
    });
}

/// Return the active UI locale code.
#[allow(dead_code)]
pub fn active_code() -> String {
    ACTIVE_LOCALE.with(|cell| cell.borrow().clone())
}

/// Translate `source` into the currently active locale.
pub fn t(source: &str) -> String {
    if source.is_empty() {
        return String::new();
    }
    let code = ACTIVE_LOCALE.with(|cell| cell.borrow().clone());
    t_for(&code, source)
}

/// Translate `source` into an explicit locale code.
pub fn t_for(code: &str, source: &str) -> String {
    if let Some(hit) = map_for(code).get(source) {
        return hit.clone();
    }
    if !code.eq_ignore_ascii_case("en") {
        if let Some(hit) = catalogs().en.get(source) {
            return hit.clone();
        }
    }
    source.to_string()
}

/// Translate `source` and substitute `{name}` placeholders.
pub fn tf(source: &str, args: &[(&str, &str)]) -> String {
    let mut out = t(source);
    for (k, v) in args {
        let needle = format!("{{{k}}}");
        out = out.replace(&needle, v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn extract_placeholders(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                if let Some(end) = s[i + 1..].find('}') {
                    let inner = &s[i + 1..i + 1 + end];
                    if !inner.is_empty()
                        && inner
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                    {
                        out.push(inner.to_string());
                    }
                    i += end + 2;
                    continue;
                }
            }
            i += 1;
        }
        out.sort();
        out
    }

    #[test]
    fn all_locales_cover_en_keys_and_are_genuinely_translated() {
        let raw_all: [(&str, &str); 9] = [
            ("en", TSV_EN),
            ("de", TSV_DE),
            ("fr", TSV_FR),
            ("es", TSV_ES),
            ("ja", TSV_JA),
            ("ko", TSV_KO),
            ("zh", TSV_ZH),
            ("en-XA", TSV_EN_XA),
            ("ar-XB", TSV_AR_XB),
        ];

        // No em dashes anywhere in any catalog.
        for (loc, raw) in raw_all {
            assert!(
                !raw.contains('\u{2014}'),
                "Catalog {loc} contains forbidden em dash (U+2014)"
            );
        }

        let cats = catalogs();
        assert!(
            cats.en.len() > 200,
            "Expected comprehensive en.tsv catalog, got {} keys",
            cats.en.len()
        );

        let all_maps: [(&str, &HashMap<String, String>); 8] = [
            ("de", &cats.de),
            ("fr", &cats.fr),
            ("es", &cats.es),
            ("ja", &cats.ja),
            ("ko", &cats.ko),
            ("zh", &cats.zh),
            ("en-XA", &cats.en_xa),
            ("ar-XB", &cats.ar_xb),
        ];

        let mut en_diff_from_de = 0usize;
        let mut fr_diff_from_en_de = 0usize;
        let mut es_diff_from_en_de = 0usize;

        for (k, en_val) in &cats.en {
            let en_ph = extract_placeholders(en_val);
            let k_ph = extract_placeholders(k);
            assert_eq!(
                k_ph, en_ph,
                "en.tsv placeholder mismatch for key '{k}': key={k_ph:?} vs val={en_ph:?}"
            );

            for (loc, map) in all_maps {
                assert!(map.contains_key(k), "Locale {loc} missing key: {k}");
                if let Some(val) = map.get(k) {
                    assert!(
                        !val.trim().is_empty(),
                        "Locale {loc} has empty value for: {k}"
                    );
                    let ph = extract_placeholders(val);
                    assert_eq!(
                        k_ph, ph,
                        "Locale {loc} placeholder mismatch for key '{k}': expected {k_ph:?}, got {ph:?}"
                    );
                }
            }

            if let Some(de_val) = cats.de.get(k) {
                if en_val != de_val {
                    en_diff_from_de += 1;
                }
                if let Some(fr_val) = cats.fr.get(k) {
                    if fr_val != en_val && fr_val != de_val {
                        fr_diff_from_en_de += 1;
                    }
                }
                if let Some(es_val) = cats.es.get(k) {
                    if es_val != en_val && es_val != de_val {
                        es_diff_from_en_de += 1;
                    }
                }
            }
        }

        let total = cats.en.len();
        assert!(
            en_diff_from_de * 100 / total >= 70,
            "en.tsv must genuinely translate German source strings (only {en_diff_from_de}/{total} differ from de.tsv)"
        );
        assert!(
            fr_diff_from_en_de * 100 / total >= 70,
            "fr.tsv must be genuinely translated ({fr_diff_from_en_de}/{total} differ from en/de)"
        );
        assert!(
            es_diff_from_en_de * 100 / total >= 70,
            "es.tsv must be genuinely translated ({es_diff_from_en_de}/{total} differ from en/de)"
        );

        // Verify CJK / Hangul scripts in ja, ko, zh
        let ja_has_cjk = cats
            .ja
            .values()
            .filter(|v| {
                v.chars().any(|c| {
                    ('\u{3040}'..='\u{30FF}').contains(&c) || ('\u{4E00}'..='\u{9FFF}').contains(&c)
                })
            })
            .count();
        let ko_has_hangul = cats
            .ko
            .values()
            .filter(|v| v.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c)))
            .count();
        let zh_has_han = cats
            .zh
            .values()
            .filter(|v| v.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)))
            .count();

        assert!(
            ja_has_cjk * 100 / total >= 80,
            "ja.tsv must contain Japanese script ({ja_has_cjk}/{total})"
        );
        assert!(
            ko_has_hangul * 100 / total >= 80,
            "ko.tsv must contain Hangul script ({ko_has_hangul}/{total})"
        );
        assert!(
            zh_has_han * 100 / total >= 80,
            "zh.tsv must contain Hanzi script ({zh_has_han}/{total})"
        );

        // Verify no duplicate keys in en.tsv
        let mut seen = BTreeSet::new();
        for line in TSV_EN.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() == 3 {
                let id = format!("{}\t{}", parts[0], parts[1]);
                assert!(seen.insert(id.clone()), "Duplicate row in en.tsv: {id}");
            }
        }
    }
}
