//! What the user reads, in the language of the system. The text of `ui/*.slint` is in `lang/` instead.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lang { Tr, En, Ru }

/// The first language of the system that the app has, or else English.
pub fn lang() -> Lang {
    static LANG: OnceLock<Lang> = OnceLock::new();
    if cfg!(test) {
        return Lang::Tr; // whatever the system of the developer speaks
    }
    *LANG.get_or_init(|| pick(sys_locale::get_locales()))
}

fn pick(locales: impl Iterator<Item = String>) -> Lang {
    locales.into_iter().find_map(|l| match l.split(['-', '_']).next()? {
        "tr" => Some(Lang::Tr),
        "en" => Some(Lang::En),
        "ru" => Some(Lang::Ru),
        _ => None,
    }).unwrap_or(Lang::En)
}

/// `format!` with the text in Turkish, English and Russian.
macro_rules! tr {
    ($tr:literal, $en:literal, $ru:literal $(, $arg:expr)* $(,)?) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::Tr => format!($tr $(, $arg)*),
            $crate::i18n::Lang::En => format!($en $(, $arg)*),
            $crate::i18n::Lang::Ru => format!($ru $(, $arg)*),
        }
    };
}
pub(crate) use tr;

/// The name in the configuration of the profile the setup makes. What the user sees is translated.
pub const SCAN_PROFILE: &str = "Automatic";

fn scan_profile_shown() -> &'static str {
    match lang() {
        Lang::Tr => "Otomatik",
        Lang::En => SCAN_PROFILE,
        Lang::Ru => "Авто",
    }
}

pub fn shown_profile(name: &str) -> &str {
    if name == SCAN_PROFILE { scan_profile_shown() } else { name }
}

pub fn stored_profile(name: &str) -> &str {
    if name == scan_profile_shown() { SCAN_PROFILE } else { name }
}

pub fn category(name: &str) -> &str {
    category_in(lang(), name)
}

fn category_in(lang: Lang, name: &str) -> &str {
    let (tr, ru) = match name {
        "Gaming & Community" => ("Oyun ve Topluluk", "Игры и сообщества"),
        "Developer, Links & Hosting" => ("Yazılım ve Bağlantı", "Разработка и ссылки"),
        "eSIM Stores" | "eSIM stores" => ("eSIM Mağazaları", "Магазины eSIM"),
        "Radio, Audio & Media" => ("Radyo, Ses ve Medya", "Радио, аудио и медиа"),
        "Sports & Tickets" => ("Spor ve Bilet", "Спорт и билеты"),
        "News & Reference" => ("Haber ve Kaynak", "Новости и справка"),
        core_engine::config::CUSTOM => ("Özel Siteler", "Свои сайты"),
        // still in the configuration of older versions
        "VPN providers" => ("VPN Sağlayıcıları", "VPN-провайдеры"),
        "Crypto exchanges" => ("Kripto Borsaları", "Криптобиржи"),
        _ => (name, name),
    };
    match lang {
        Lang::Tr => tr,
        Lang::En => name,
        Lang::Ru => ru,
    }
}

/// What the other crates say in English, in Turkish and in Russian. In this order, because some contain others.
const ERRORS: &[(&str, &str, &str)] = &[
    ("no usable DNS server answered", "hiçbir DNS sunucusundan düzgün yanıt alınamadı; internet bağlantınızı kontrol edin", "ни один DNS-сервер не дал верного ответа; проверьте подключение к интернету"),
    ("empty strategy", "bayraklar boş olamaz", "флаги не могут быть пустыми"),
    ("unsupported option", "desteklenmeyen seçenek", "неподдерживаемый параметр"),
    ("unsupported desync mode", "desteklenmeyen desync modu", "неподдерживаемый режим desync"),
    ("unsupported fooling", "desteklenmeyen fooling türü", "неподдерживаемый тип fooling"),
    ("only one split mode is allowed", "yalnızca bir bölme modu kullanılabilir", "можно указать только один режим разбиения"),
    ("--dpi-desync is missing", "--dpi-desync eksik", "отсутствует --dpi-desync"),
    ("fakes need --dpi-desync-ttl or --dpi-desync-fooling", "sahte paketler için --dpi-desync-ttl veya --dpi-desync-fooling gerekli", "для фейковых пакетов нужен --dpi-desync-ttl или --dpi-desync-fooling"),
    ("repeats must be 1-64", "tekrar sayısı 1-64 arasında olmalı", "число повторов должно быть от 1 до 64"),
    ("split modes only support a positive number as seqovl", "bölme modlarında seqovl pozitif bir sayı olmalı", "в режимах разбиения seqovl должен быть положительным числом"),
    ("needs --split-pos or --tlsrec", "--split-pos veya --tlsrec gerekli", "нужен --split-pos или --tlsrec"),
    ("altorder must be 0-3 plus 0, 8 or 16", "altorder 0-3 ile 0, 8 veya 16'nın toplamı olmalı", "altorder должен быть суммой 0-3 и 0, 8 или 16"),
    ("more than 64 split positions", "en fazla 64 bölme konumu girilebilir", "можно указать не более 64 позиций разбиения"),
    ("invalid split position", "geçersiz bölme konumu", "неверная позиция разбиения"),
    ("invalid number", "geçersiz sayı", "неверное число"),
    ("invalid fake-tls-mod", "geçersiz fake-tls-mod", "неверный fake-tls-mod"),
    ("expected 0xHEX, got", "0xHEX biçiminde olmalı, girilen:", "нужен формат 0xHEX, введено:"),
    ("invalid '", "geçersiz değer '", "неверное значение '"),
    ("invalid DoH address", "Geçersiz DoH adresi", "Неверный адрес DoH"),
    ("invalid DoT port", "Geçersiz DoT portu", "Неверный порт DoT"),
    ("invalid DoT host", "Geçersiz DoT sunucusu", "Неверный сервер DoT"),
    ("expected https://…, tls://… or an IP address", "https://…, tls://… veya bir IP adresi girin", "введите https://…, tls://… или IP-адрес"),
    ("administrator access was not granted", "yönetici izni verilmedi", "права администратора не предоставлены"),
    ("WinDivert driver failed to load", "WinDivert sürücüsü yüklenemedi", "не удалось загрузить драйвер WinDivert"),
    ("failed to start elevated helper", "yönetici yardımcısı başlatılamadı", "не удалось запустить помощник с правами администратора"),
    ("the running service did not stop in time", "çalışan servis durmuyor", "работающая служба не останавливается"),
    ("unexpected helper process", "beklenmeyen yardımcı süreç", "неожиданный вспомогательный процесс"),
    ("this init system is not supported", "bu sistemin servis yöneticisi desteklenmiyor", "система инициализации не поддерживается"),
    ("add services.quietbox to your NixOS configuration first", "önce NixOS yapılandırmanıza services.quietbox ekleyin", "сначала добавьте services.quietbox в конфигурацию NixOS"),
    ("remove services.quietbox from your NixOS configuration", "NixOS yapılandırmanızdan services.quietbox'ı kaldırın", "удалите services.quietbox из конфигурации NixOS"),
    ("cannot be used in a service file", "servis dosyasında kullanılamıyor", "нельзя использовать в файле службы"),
    ("no usable firewall", "kullanılabilir güvenlik duvarı yok", "нет подходящего межсетевого экрана"),
    ("a part of the service stopped", "servisin bir bölümü durdu", "часть службы остановилась"),
    ("the strategy of", "strateji paketlere uygun değil:", "стратегия не подходит для пакетов:"),
    (" is not for packets", "", ""),
    ("not a packet strategy", "strateji paketlere uygun değil", "стратегия не подходит для пакетов"),
    ("settings: ", "ayarlar: ", "настройки: "),
    (" is missing", " bulunamadı", " не найден"),
    ("Permission denied", "İzin verilmedi", "Доступ запрещён"),
    ("Access is denied", "İzin verilmedi", "Доступ запрещён"),
    ("No such file or directory", "Dosya veya klasör bulunamadı", "Файл или папка не найдены"),
    ("The system cannot find the file specified", "Dosya veya klasör bulunamadı", "Файл или папка не найдены"),
    ("The service cannot be started", "Servis başlatılamadı", "Не удалось запустить службу"),
    ("No space left on device", "Diskte yer kalmadı", "На диске нет места"),
];

/// Anything unknown, such as the output of a system tool, stays as it is.
pub fn error(e: impl ToString) -> String {
    error_in(lang(), e)
}

fn error_in(lang: Lang, e: impl ToString) -> String {
    ERRORS.iter().fold(e.to_string(), |s, (en, tr, ru)| match lang {
        Lang::Tr => s.replace(en, tr),
        Lang::En => s,
        Lang::Ru => s.replace(en, ru),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_engine::strategy::Strategy;
    use dns_resolver::Server;

    #[test]
    fn built_in_names_are_translated() {
        for c in core_engine::config::Config::default().categories {
            assert_ne!(category_in(Lang::Tr, &c.name), c.name);
            assert_ne!(category_in(Lang::Ru, &c.name), c.name);
        }
        assert_eq!(stored_profile(shown_profile(SCAN_PROFILE)), SCAN_PROFILE);
        assert_eq!(stored_profile(shown_profile("Oyun")), "Oyun");
    }

    #[test]
    fn picks_a_language_the_app_has() {
        let pick = |l: &[&str]| pick(l.iter().map(|s| s.to_string()));
        assert_eq!(pick(&["ru-RU", "en-US"]), Lang::Ru);
        assert_eq!(pick(&["de-DE", "tr-TR"]), Lang::Tr);
        assert_eq!(pick(&["de-DE"]), Lang::En);
        assert_eq!(pick(&[]), Lang::En);
    }

    /// Slint shows a text that is missing in `lang/` in Turkish, without a warning.
    #[test]
    fn slint_text_is_translated() {
        let ui = concat!(include_str!("../ui/app.slint"), include_str!("../ui/widgets.slint"));
        for po in [include_str!("../lang/en/LC_MESSAGES/ui-slint.po"), include_str!("../lang/ru/LC_MESSAGES/ui-slint.po")] {
            let po = po.replace("\r\n", "\n"); // git checks out CRLF on Windows
            for call in ui.split("@tr(").skip(1) {
                let mut quoted = call.split('"').skip(1).step_by(2);
                let first = quoted.next().unwrap();
                let entry = if call[first.len() + 2..].starts_with(" =>") {
                    format!("msgctxt \"{first}\"\nmsgid \"{}\"\nmsgstr \"", quoted.next().unwrap())
                } else {
                    format!("\n\nmsgid \"{first}\"\nmsgstr \"")
                };
                let (_, text) = po.split_once(&entry).unwrap_or_else(|| panic!("not in lang/: {entry}"));
                assert!(!text.starts_with('"'), "empty: {entry}");
            }
        }
    }

    /// Fails when the engine words an error differently.
    #[test]
    fn errors_are_translated() {
        for (flags, text) in [
            ("", "bayraklar boş olamaz"),
            ("--dpi-desync=x", "desteklenmeyen desync modu 'x'"),
            ("--dpi-desync=fake", "sahte paketler için --dpi-desync-ttl veya --dpi-desync-fooling gerekli"),
            ("--dpi-desync=fake --x", "desteklenmeyen seçenek '--x'"),
            ("--dpi-desync=fake --dpi-desync-ttl=x", "--dpi-desync-ttl: geçersiz sayı 'x'"),
            ("--dpi-desync=multisplit --ip-id=x", "--ip-id: geçersiz değer 'x'"),
            ("--dpi-desync=multisplit --dpi-desync-split-pos=x", "geçersiz bölme konumu 'x'"),
            ("--dpi-desync-ttl=3", "--dpi-desync eksik"),
            ("--dpi-desync=multisplit,fakedsplit", "yalnızca bir bölme modu kullanılabilir"),
            ("--dpi-desync=multisplit --dpi-desync-repeats=0", "tekrar sayısı 1-64 arasında olmalı"),
            ("--dpi-desync=multisplit --dpi-desync-split-seqovl=midsld", "bölme modlarında seqovl pozitif bir sayı olmalı"),
            ("--disorder", "--split-pos veya --tlsrec gerekli"),
        ] {
            let e = flags.parse::<Strategy>().unwrap_err();
            assert_ne!(error_in(Lang::Ru, &e), e);
            assert_eq!(error(e), text);
        }
        assert_eq!(error("x".parse::<Server>().err().unwrap()), "https://…, tls://… veya bir IP adresi girin");
        assert_eq!(error("tls://a:x".parse::<Server>().err().unwrap()), "Geçersiz DoT portu");
        assert_eq!(error("the strategy of \"a\" is not for packets"), "strateji paketlere uygun değil: \"a\"");
        assert_eq!(error("WinDivert.dll is missing"), "WinDivert.dll bulunamadı");
        assert_eq!(error("WinDivert64.sys is missing"), "WinDivert64.sys bulunamadı");
        assert_eq!(error("WinDivert driver failed to load: Access is denied"), "WinDivert sürücüsü yüklenemedi: İzin verilmedi");
        assert_eq!(error("failed to start elevated helper"), "yönetici yardımcısı başlatılamadı");
    }
}
