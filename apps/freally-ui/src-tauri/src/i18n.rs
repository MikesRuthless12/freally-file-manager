//! Fluent-lite translations for the Tauri shell.
//!
//! All 18 `freally.ftl` files are `include_str!`'d at compile time
//! so the packaged binary is self-contained. The parser is the same
//! "first `key = value` token per line, skip continuations and
//! comments" shape used by `xtask i18n-lint`; Phase 11 swaps the
//! body for real `fluent-rs` so placeables, plural rules, and
//! attributes start working.

use std::collections::HashMap;

const LOCALES: &[(&str, &str)] = &[
    ("en", include_str!("../../../../locales/en/freally.ftl")),
    ("es", include_str!("../../../../locales/es/freally.ftl")),
    (
        "zh-CN",
        include_str!("../../../../locales/zh-CN/freally.ftl"),
    ),
    ("hi", include_str!("../../../../locales/hi/freally.ftl")),
    ("ar", include_str!("../../../../locales/ar/freally.ftl")),
    (
        "pt-BR",
        include_str!("../../../../locales/pt-BR/freally.ftl"),
    ),
    ("ru", include_str!("../../../../locales/ru/freally.ftl")),
    ("ja", include_str!("../../../../locales/ja/freally.ftl")),
    ("de", include_str!("../../../../locales/de/freally.ftl")),
    ("fr", include_str!("../../../../locales/fr/freally.ftl")),
    ("ko", include_str!("../../../../locales/ko/freally.ftl")),
    ("it", include_str!("../../../../locales/it/freally.ftl")),
    ("tr", include_str!("../../../../locales/tr/freally.ftl")),
    ("vi", include_str!("../../../../locales/vi/freally.ftl")),
    ("pl", include_str!("../../../../locales/pl/freally.ftl")),
    ("nl", include_str!("../../../../locales/nl/freally.ftl")),
    ("id", include_str!("../../../../locales/id/freally.ftl")),
    ("uk", include_str!("../../../../locales/uk/freally.ftl")),
];

const FALLBACK_LOCALE: &str = "en";

pub fn translations(locale: &str) -> HashMap<String, String> {
    // Through `normalise`, so `es-MX`, `pt-br` and `FR` get their language,
    // not English (Gemini's review, B-81).
    let content = lookup(&normalise(locale)).unwrap_or_else(|| {
        lookup(FALLBACK_LOCALE).expect("built-in `en` locale is always present")
    });
    parse(content)
}

pub fn available_locales() -> Vec<String> {
    LOCALES.iter().map(|(c, _)| (*c).to_string()).collect()
}

/// Read the OS's current locale preference. Tauri 2.x exposes this
/// via `sys_locale` transitively; since we want zero extra deps in
/// Phase 5 we use the `LANG` / `LC_ALL` / `USERLANGUAGE` env vars,
/// falling back to `en` when nothing is set.
pub fn system_locale() -> String {
    fn from_env(var: &str) -> Option<String> {
        std::env::var(var).ok().and_then(|raw| {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed == "C" || trimmed == "POSIX" {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
    }
    // Priority order matches POSIX: LC_ALL > LC_MESSAGES > LANG.
    // Windows exposes UI language via `LANG` in modern WSL / MSYS
    // bashes; the webview's `navigator.language` is the authoritative
    // source anyway, and the frontend uses that first.
    for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Some(raw) = from_env(var) {
            return normalise(&raw);
        }
    }
    FALLBACK_LOCALE.to_string()
}

/// Normalise a locale string like `es_MX.UTF-8` → `es`. Matches the
/// directory names we ship under `locales/`, falling back to the
/// language code when we don't have an exact match.
fn normalise(raw: &str) -> String {
    // Strip encoding suffix (`es_MX.UTF-8` → `es_MX`).
    let without_encoding = raw.split('.').next().unwrap_or(raw);
    // Convert POSIX underscore to BCP-47 dash (`es_MX` → `es-MX`).
    let bcp47 = without_encoding.replace('_', "-");

    // Exact match (case-sensitive for BCP-47 region; the shipped
    // directory names are `pt-BR` and `zh-CN`).
    if LOCALES.iter().any(|(c, _)| *c == bcp47) {
        return bcp47;
    }
    // Case-insensitive region match (`pt-br` → `pt-BR`).
    for (code, _) in LOCALES {
        if code.eq_ignore_ascii_case(&bcp47) {
            return (*code).to_string();
        }
    }
    // Language-only fallback, in any case: `es-MX` → `es`, `DE-at` → `de`;
    // and a language shipped only with a region takes it: `zh` → `zh-CN`,
    // `pt-PT` → `pt-BR` (B-81).
    let language = bcp47.split('-').next().unwrap_or(&bcp47);
    let language_of = |code: &str| code.split('-').next().unwrap_or(code).to_string();
    if let Some((code, _)) = LOCALES
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(language))
        .or_else(|| {
            LOCALES
                .iter()
                .find(|(c, _)| language_of(c).eq_ignore_ascii_case(language))
        })
    {
        return (*code).to_string();
    }
    FALLBACK_LOCALE.to_string()
}

fn lookup(code: &str) -> Option<&'static str> {
    LOCALES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, content)| *content)
}

/// Minimal Fluent parser: collects `key = value` lines.
///
/// - Lines starting with whitespace, `.`, `*`, `[`, `}`, or `#` are
///   skipped (continuations / attributes / variants / comments).
/// - Terms (`-name = ...`) are emitted with the leading `-`.
/// - Values are captured verbatim, including any trailing Fluent
///   continuation syntax — Phase 11 replaces this with real
///   `fluent-rs` parsing.
fn parse(content: &str) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    for raw in content.lines() {
        if raw.is_empty() {
            continue;
        }
        let first = match raw.chars().next() {
            Some(c) => c,
            None => continue,
        };
        if matches!(first, ' ' | '\t' | '.' | '*' | '[' | '}' | '#') {
            continue;
        }
        let Some((ident, value)) = raw.split_once('=') else {
            continue;
        };
        let key = ident.trim();
        if key.is_empty() {
            continue;
        }
        out.insert(key.to_string(), value.trim().to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_locale_has_app_name() {
        for (code, _) in LOCALES {
            let t = translations(code);
            assert!(t.contains_key("app-name"), "{code} missing app-name");
        }
    }

    #[test]
    fn unknown_locale_falls_back_to_en() {
        let t = translations("klingon");
        assert!(t.contains_key("app-name"));
    }

    #[test]
    fn normalise_maps_posix_to_bcp47() {
        assert_eq!(normalise("es_MX.UTF-8"), "es");
        assert_eq!(normalise("pt_BR.UTF-8"), "pt-BR");
        assert_eq!(normalise("zh_CN"), "zh-CN");
        assert_eq!(normalise("fr-FR"), "fr");
        assert_eq!(normalise("de"), "de");
    }

    #[test]
    fn normalise_unknown_falls_back() {
        assert_eq!(normalise("kl-KLI"), FALLBACK_LOCALE);
    }

    /// B-81 (Gemini, 2026-12-01): `translations` looked the tag up exactly,
    /// so a regional or differently cased one (`es-MX`, `pt-br`, `FR`) got
    /// English, and the language fallback matched its case exactly.
    #[test]
    fn a_regional_or_cased_tag_gets_its_language() {
        let english = translations("en");
        for (tag, code) in [
            ("es-MX", "es"),
            ("pt-br", "pt-BR"),
            ("FR", "fr"),
            ("DE-at", "de"),
            ("zh", "zh-CN"),
            ("pt-PT", "pt-BR"),
        ] {
            assert_eq!(normalise(tag), code, "{tag}");
            let got = translations(tag);
            assert_eq!(got, translations(code), "{tag}");
            assert_ne!(got, english, "{tag} is not English");
        }
    }
}
