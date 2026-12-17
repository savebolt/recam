//! Which language the app speaks, and the few strings the backend shows itself (tray menu).
//! The window's strings live in app/src/lib/locales.

/// Same codes as `LANGUAGES` in app/src/lib/i18n.ts.
pub const SUPPORTED_LANGUAGES: &[&str] =
    &["en", "de", "es", "fr", "it", "pl", "pt-BR", "tr", "uk", "ru", "ja", "ko", "zh-CN"];

/// The language to use: the user's choice if it is supported, else the closest match for a
/// Windows locale like `pt-PT` or `zh-Hans-CN`, else English.
pub fn resolve(choice: Option<&str>, system_locale: &str) -> &'static str {
    if let Some(code) = choice.and_then(|c| SUPPORTED_LANGUAGES.iter().find(|s| s.eq_ignore_ascii_case(c))) {
        return code;
    }
    let primary = system_locale.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    match primary.as_str() {
        "pt" => "pt-BR",
        "zh" => "zh-CN",
        // Belarusian users usually read Russian better than English.
        "be" => "ru",
        p => SUPPORTED_LANGUAGES.iter().find(|s| **s == p).copied().unwrap_or("en"),
    }
}

pub struct TrayTexts {
    pub on: &'static str,
    pub off: &'static str,
    pub open: &'static str,
    pub quit: &'static str,
    pub tooltip_on: &'static str,
    pub tooltip_off: &'static str,
    pub mic_on: &'static str,
    pub mic_off: &'static str,
    pub status_mic_only: &'static str,
}

pub fn tray(language: &str) -> TrayTexts {
    let [on, off, open, quit, tooltip_on, tooltip_off, mic_on, mic_off, status_mic_only] = match language {
        "ru" => [
            "Ð’ÐºÐ»ÑŽÑ‡Ð¸Ñ‚ÑŒ ÐºÐ°Ð¼ÐµÑ€Ñƒ", "Ð’Ñ‹ÐºÐ»ÑŽÑ‡Ð¸Ñ‚ÑŒ ÐºÐ°Ð¼ÐµÑ€Ñƒ", "ÐžÑ‚ÐºÑ€Ñ‹Ñ‚ÑŒ Recam", "Ð’Ñ‹Ñ…Ð¾Ð´",
            "Recam â€” ÐºÐ°Ð¼ÐµÑ€Ð° Ð²ÐºÐ»ÑŽÑ‡ÐµÐ½Ð°", "Recam â€” ÐºÐ°Ð¼ÐµÑ€Ð° Ð²Ñ‹ÐºÐ»ÑŽÑ‡ÐµÐ½Ð°",
            "Ð’ÐºÐ»ÑŽÑ‡Ð¸Ñ‚ÑŒ Ð¼Ð¸ÐºÑ€Ð¾Ñ„Ð¾Ð½", "Ð’Ñ‹ÐºÐ»ÑŽÑ‡Ð¸Ñ‚ÑŒ Ð¼Ð¸ÐºÑ€Ð¾Ñ„Ð¾Ð½", "ÐœÐ¸ÐºÑ€Ð¾Ñ„Ð¾Ð½ Ð²ÐºÐ»ÑŽÑ‡Ñ‘Ð½",
        ],
        "uk" => [
            "Ð£Ð²Ñ–Ð¼ÐºÐ½ÑƒÑ‚Ð¸ ÐºÐ°Ð¼ÐµÑ€Ñƒ", "Ð’Ð¸Ð¼ÐºÐ½ÑƒÑ‚Ð¸ ÐºÐ°Ð¼ÐµÑ€Ñƒ", "Ð’Ñ–Ð´ÐºÑ€Ð¸Ñ‚Ð¸ Recam", "Ð’Ð¸Ñ…Ñ–Ð´",
            "Recam â€” ÐºÐ°Ð¼ÐµÑ€Ñƒ ÑƒÐ²Ñ–Ð¼ÐºÐ½ÐµÐ½Ð¾", "Recam â€” ÐºÐ°Ð¼ÐµÑ€Ñƒ Ð²Ð¸Ð¼ÐºÐ½ÐµÐ½Ð¾",
            "Ð£Ð²Ñ–Ð¼ÐºÐ½ÑƒÑ‚Ð¸ Ð¼Ñ–ÐºÑ€Ð¾Ñ„Ð¾Ð½", "Ð’Ð¸Ð¼ÐºÐ½ÑƒÑ‚Ð¸ Ð¼Ñ–ÐºÑ€Ð¾Ñ„Ð¾Ð½", "ÐœÑ–ÐºÑ€Ð¾Ñ„Ð¾Ð½ ÑƒÐ²Ñ–Ð¼ÐºÐ½ÐµÐ½Ð¾",
        ],
        "de" => [
            "Kamera einschalten", "Kamera ausschalten", "Recam Ã¶ffnen", "Beenden",
            "Recam â€“ Kamera an", "Recam â€“ Kamera aus",
            "Mikrofon einschalten", "Mikrofon ausschalten", "Mikrofon an",
        ],
        "fr" => [
            "Allumer la camÃ©ra", "Ã‰teindre la camÃ©ra", "Ouvrir Recam", "Quitter",
            "Recam â€” camÃ©ra allumÃ©e", "Recam â€” camÃ©ra Ã©teinte",
            "Activer le micro", "DÃ©sactiver le micro", "Micro activÃ©",
        ],
        "es" => [
            "Encender cÃ¡mara", "Apagar cÃ¡mara", "Abrir Recam", "Salir",
            "Recam: cÃ¡mara encendida", "Recam: cÃ¡mara apagada",
            "Activar micrÃ³fono", "Desactivar micrÃ³fono", "MicrÃ³fono activado",
        ],
        "pt-BR" => [
            "Ligar cÃ¢mera", "Desligar cÃ¢mera", "Abrir o Recam", "Sair",
            "Recam â€” cÃ¢mera ligada", "Recam â€” cÃ¢mera desligada",
            "Ligar microfone", "Desligar microfone", "Microfone ligado",
        ],
        "it" => [
            "Accendi fotocamera", "Spegni fotocamera", "Apri Recam", "Esci",
            "Recam â€” fotocamera accesa", "Recam â€” fotocamera spenta",
            "Attiva microfono", "Disattiva microfono", "Microfono attivo",
        ],
        "pl" => [
            "WÅ‚Ä…cz kamerÄ™", "WyÅ‚Ä…cz kamerÄ™", "OtwÃ³rz Recam", "ZakoÅ„cz",
            "Recam â€” kamera wÅ‚Ä…czona", "Recam â€” kamera wyÅ‚Ä…czona",
            "WÅ‚Ä…cz mikrofon", "WyÅ‚Ä…cz mikrofon", "Mikrofon wÅ‚Ä…czony",
        ],
        "tr" => [
            "KamerayÄ± aÃ§", "KamerayÄ± kapat", "Recamâ€™i aÃ§", "Ã‡Ä±kÄ±ÅŸ",
            "Recam â€” kamera aÃ§Ä±k", "Recam â€” kamera kapalÄ±",
            "Mikrofonu aÃ§", "Mikrofonu kapat", "Mikrofon aÃ§Ä±k",
        ],
        "zh-CN" => [
            "æ‰“å¼€æ‘„åƒå¤´", "å…³é—­æ‘„åƒå¤´", "æ‰“å¼€ Recam", "é€€å‡º",
            "Recam â€” æ‘„åƒå¤´å·²æ‰“å¼€", "Recam â€” æ‘„åƒå¤´å·²å…³é—­",
            "æ‰“å¼€éº¦å…‹é£Ž", "å…³é—­éº¦å…‹é£Ž", "éº¦å…‹é£Žå·²æ‰“å¼€",
        ],
        "ja" => [
            "ã‚«ãƒ¡ãƒ©ã‚’ã‚ªãƒ³", "ã‚«ãƒ¡ãƒ©ã‚’ã‚ªãƒ•", "Recam ã‚’é–‹ã", "çµ‚äº†",
            "Recam â€” ã‚«ãƒ¡ãƒ© ã‚ªãƒ³", "Recam â€” ã‚«ãƒ¡ãƒ© ã‚ªãƒ•",
            "ãƒžã‚¤ã‚¯ã‚’ã‚ªãƒ³", "ãƒžã‚¤ã‚¯ã‚’ã‚ªãƒ•", "ãƒžã‚¤ã‚¯ ã‚ªãƒ³",
        ],
        "ko" => [
            "ì¹´ë©”ë¼ ì¼œê¸°", "ì¹´ë©”ë¼ ë„ê¸°", "Recam ì—´ê¸°", "ì¢…ë£Œ",
            "Recam â€” ì¹´ë©”ë¼ ì¼œì§", "Recam â€” ì¹´ë©”ë¼ êº¼ì§",
            "ë§ˆì´í¬ ì¼œê¸°", "ë§ˆì´í¬ ë„ê¸°", "ë§ˆì´í¬ ì¼œì§",
        ],
        _ => [
            "Turn camera on", "Turn camera off", "Open Recam", "Quit",
            "Recam â€” camera on", "Recam â€” camera off",
            "Turn microphone on", "Turn microphone off", "Microphone on",
        ],
    };
    TrayTexts { on, off, open, quit, tooltip_on, tooltip_off, mic_on, mic_off, status_mic_only }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_choice_then_system() {
        assert_eq!(resolve(Some("de"), "ru-RU"), "de");
        assert_eq!(resolve(Some("pt-br"), "en-US"), "pt-BR");
        assert_eq!(resolve(Some("xx"), "ru-RU"), "ru");
        assert_eq!(resolve(None, "pt-PT"), "pt-BR");
        assert_eq!(resolve(None, "zh-Hans-CN"), "zh-CN");
        assert_eq!(resolve(None, "ja_JP"), "ja");
        assert_eq!(resolve(None, "nl-NL"), "en");
        assert_eq!(resolve(None, ""), "en");
    }

    #[test]
    fn every_language_has_tray_texts() {
        let en = tray("en");
        for &code in SUPPORTED_LANGUAGES {
            let t = tray(code);
            assert!(!t.mic_on.is_empty() && !t.mic_off.is_empty() && !t.status_mic_only.is_empty(), "{code}");
            if code != "en" {
                assert_ne!(t.quit, en.quit, "{code}");
                assert_ne!(t.mic_on, en.mic_on, "{code}");
                assert_ne!(t.mic_off, en.mic_off, "{code}");
                assert_ne!(t.status_mic_only, en.status_mic_only, "{code}");
            }
        }
    }
}

