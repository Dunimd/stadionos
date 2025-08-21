/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use core::fmt;
use alloc::format;
use alloc::vec::Vec;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

/// 语言代码
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LanguageCode {
    code: String,
    script: Option<String>,
    region: Option<String>,
}

impl LanguageCode {
    pub fn new(code: &str) -> Self {
        let parts: Vec<&str> = code.split('-').collect();
        
        let code = parts[0].to_string();
        let mut script = None;
        let mut region = None;
        
        for part in &parts[1..] {
            if part.len() == 4 && part.chars().all(|c| c.is_ascii_uppercase()) {
                script = Some(part.to_string());
            } else if part.len() == 2 && part.chars().all(|c| c.is_ascii_uppercase()) {
                region = Some(part.to_string());
            }
        }
        
        Self { code, script, region }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn script(&self) -> Option<&str> {
        self.script.as_deref()
    }

    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    pub fn to_string(&self) -> String {
        let mut result = self.code.clone();
        
        if let Some(ref script) = self.script {
            result.push('-');
            result.push_str(script);
        }
        
        if let Some(ref region) = self.region {
            result.push('-');
            result.push_str(region);
        }
        
        result
    }

    pub fn is_valid(&self) -> bool {
        !self.code.is_empty() && self.code.len() <= 3
    }
}

impl fmt::Display for LanguageCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

/// 本地化字符串
#[derive(Debug, Clone)]
pub struct LocalizedString {
    key: String,
    translations: BTreeMap<LanguageCode, String>,
    context: Option<String>,
}

impl LocalizedString {
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_string(),
            translations: BTreeMap::new(),
            context: None,
        }
    }

    pub fn with_context(mut self, context: &str) -> Self {
        self.context = Some(context.to_string());
        self
    }

    pub fn add_translation(mut self, language: LanguageCode, translation: &str) -> Self {
        self.translations.insert(language, translation.to_string());
        self
    }

    pub fn get(&self, language: &LanguageCode) -> Option<&str> {
        self.translations.get(language).map(|s| s.as_str())
    }

    pub fn get_or_default<'a>(&'a self, language: &LanguageCode, default: &'a str) -> &'a str {
        self.get(language).unwrap_or(default)
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn context(&self) -> Option<&str> {
        self.context.as_deref()
    }

    pub fn languages(&self) -> Vec<LanguageCode> {
        self.translations.keys().cloned().collect()
    }
}

/// 国际化管理器
pub struct I18nManager {
    current_language: LanguageCode,
    fallback_language: LanguageCode,
    strings: BTreeMap<String, LocalizedString>,
    formats: BTreeMap<String, String>,
}

impl I18nManager {
    pub fn new() -> Self {
        Self {
            current_language: LanguageCode::new("en"),
            fallback_language: LanguageCode::new("en"),
            strings: BTreeMap::new(),
            formats: BTreeMap::new(),
        }
    }

    pub fn set_language(&mut self, language: LanguageCode) {
        self.current_language = language;
    }

    pub fn set_fallback_language(&mut self, language: LanguageCode) {
        self.fallback_language = language;
    }

    pub fn current_language(&self) -> &LanguageCode {
        &self.current_language
    }

    pub fn fallback_language(&self) -> &LanguageCode {
        &self.fallback_language
    }

    pub fn add_string(&mut self, string: LocalizedString) {
        self.strings.insert(string.key.clone(), string);
    }

    pub fn get_string(&self, key: &str) -> Option<&str> {
        self.strings
            .get(key)
            .and_then(|s| s.get(&self.current_language))
            .or_else(|| {
                self.strings
                    .get(key)
                    .and_then(|s| s.get(&self.fallback_language))
            })
    }

    pub fn get_string_with_args(&self, key: &str, args: &[(&str, &str)]) -> String {
        let template = self.get_string(key).unwrap_or(key);
        let mut result = template.to_string();
        
        for (name, value) in args {
            result = result.replace(&format!("{{{}}}", name), value);
        }
        
        result
    }

    pub fn has_string(&self, key: &str) -> bool {
        self.strings.contains_key(key)
    }

    pub fn remove_string(&mut self, key: &str) {
        self.strings.remove(key);
    }

    pub fn add_format(&mut self, name: &str, format: &str) {
        self.formats.insert(name.to_string(), format.to_string());
    }

    pub fn get_format(&self, name: &str) -> Option<&str> {
        self.formats.get(name).map(|s| s.as_str())
    }

    pub fn format_number(&self, number: f64, locale: &LanguageCode) -> String {
        match locale.code() {
            "en" => format!("{:.2}", number),
            "de" => format!("{:.2}", number).replace('.', ","),
            "fr" => format!("{:.2}", number).replace('.', ","),
            "zh" => format!("{:.2}", number),
            "ja" => format!("{:.2}", number),
            _ => format!("{:.2}", number),
        }
    }

    pub fn format_currency(&self, amount: f64, currency: &str, locale: &LanguageCode) -> String {
        match locale.code() {
            "en" => format!("${:.2}", amount),
            "de" => format!("{:.2} €", amount),
            "fr" => format!("{:.2} €", amount),
            "zh" => format!("¥{:.2}", amount),
            "ja" => format!("¥{:.2}", amount),
            _ => format!("{} {:.2}", currency, amount),
        }
    }

    pub fn format_date(&self, year: u32, month: u32, day: u32, locale: &LanguageCode) -> String {
        match locale.code() {
            "en" => format!("{}/{}/{:02}", month, day, year % 100),
            "de" => format!("{:02}.{:02}.{:04}", day, month, year),
            "fr" => format!("{:02}/{:02}/{:04}", day, month, year),
            "zh" => format!("{:04}年{:02}月{:02}日", year, month, day),
            "ja" => format!("{:04}年{:02}月{:02}日", year, month, day),
            _ => format!("{}-{:02}-{:02}", year, month, day),
        }
    }

    pub fn format_time(&self, hour: u32, minute: u32, second: u32, locale: &LanguageCode) -> String {
        match locale.code() {
            "en" => format!("{:02}:{:02}:{:02} {}", 
                if hour > 12 { hour - 12 } else { hour }, 
                minute, second, 
                if hour >= 12 { "PM" } else { "AM" }),
            "de" => format!("{:02}:{:02}:{:02}", hour, minute, second),
            "fr" => format!("{:02}h{:02}:{:02}", hour, minute, second),
            "zh" => format!("{:02}:{:02}:{:02}", hour, minute, second),
            "ja" => format!("{:02}:{:02}:{:02}", hour, minute, second),
            _ => format!("{:02}:{:02}:{:02}", hour, minute, second),
        }
    }

    pub fn pluralize(&self, count: u32, singular: &str, plural: &str, locale: &LanguageCode) -> String {
        match locale.code() {
            "en" => {
                if count == 1 {
                    format!("{} {}", count, singular)
                } else {
                    format!("{} {}", count, plural)
                }
            }
            "de" => {
                if count == 1 {
                    format!("{} {}", count, singular)
                } else {
                    format!("{} {}", count, plural)
                }
            }
            "fr" => {
                if count <= 1 {
                    format!("{} {}", count, singular)
                } else {
                    format!("{} {}", count, plural)
                }
            }
            "zh" => format!("{} {}", count, singular),
            "ja" => format!("{} {}", count, singular),
            _ => format!("{} {}", count, if count == 1 { singular } else { plural }),
        }
    }

    pub fn load_translations(&mut self, language: &LanguageCode, translations: &[(&str, &str)]) {
        for (key, value) in translations {
            if let Some(string) = self.strings.get_mut(*key) {
                string.translations.insert(language.clone(), value.to_string());
            } else {
                let string = LocalizedString::new(key)
                    .add_translation(language.clone(), value);
                self.add_string(string);
            }
        }
    }

    pub fn save_translations(&self, language: &LanguageCode) -> String {
        let mut output = String::new();
        output.push_str(&format!("# Translations for {}\n\n", language));
        
        for (key, string) in &self.strings {
            if let Some(translation) = string.get(language) {
                output.push_str(&format!("{} = {}\n", key, translation));
            }
        }
        
        output
    }

    pub fn load_from_file(&mut self, _path: &str, _language: &LanguageCode) -> Result<(), &'static str> {
        // 简化的文件加载
        debug_info!("Loading translations from: {}", _path);
        Ok(())
    }

    pub fn save_to_file(&self, _path: &str, _language: &LanguageCode) -> Result<(), &'static str> {
        // 简化的文件保存
        debug_info!("Saving translations to: {}", _path);
        Ok(())
    }

    pub fn get_supported_languages(&self) -> Vec<LanguageCode> {
        let mut languages = Vec::new();
        
        for string in self.strings.values() {
            for lang in string.languages() {
                if !languages.contains(&lang) {
                    languages.push(lang);
                }
            }
        }
        
        languages
    }

    pub fn detect_language(&self) -> LanguageCode {
        // 简化的语言检测
        LanguageCode::new("en")
    }

    pub fn auto_translate(&mut self, target_language: &LanguageCode) {
        // 简化的自动翻译
        debug_info!("Auto-translating to: {}", target_language);
    }

    pub fn validate_translations(&self) -> Vec<String> {
        let mut issues = Vec::new();
        
        for (key, string) in &self.strings {
            let supported = self.get_supported_languages();
            for lang in &supported {
                if string.get(lang).is_none() {
                    issues.push(format!("Missing translation for {} in {}", key, lang));
                }
            }
        }
        
        issues
    }
}

/// 翻译宏
#[macro_export]
macro_rules! tr {
    ($i18n:expr, $key:expr) => {
        $i18n.get_string($key).unwrap_or($key)
    };
    
    ($i18n:expr, $key:expr, $($name:ident = $value:expr),+) => {{
        let mut args = Vec::new();
        $(
            args.push((stringify!($name), $value.as_ref()));
        )+
        $i18n.get_string_with_args($key, &args)
    }};
}

/// 预定义的常用语言
pub const LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("zh-CN", "中文 (简体)"),
    ("zh-TW", "中文 (繁體)"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("es", "Español"),
    ("ru", "Русский"),
    ("ar", "العربية"),
];

/// 预定义的常用翻译
pub const COMMON_TRANSLATIONS: &[(&str, &[(&str, &str)])] = &[
    ("welcome", &[
        ("en", "Welcome"),
        ("zh-CN", "欢迎"),
        ("zh-TW", "歡迎"),
        ("ja", "ようこそ"),
        ("ko", "환영합니다"),
        ("de", "Willkommen"),
        ("fr", "Bienvenue"),
        ("es", "Bienvenido"),
    ]),
    ("error", &[
        ("en", "Error"),
        ("zh-CN", "错误"),
        ("zh-TW", "錯誤"),
        ("ja", "エラー"),
        ("ko", "오류"),
        ("de", "Fehler"),
        ("fr", "Erreur"),
        ("es", "Error"),
    ]),
    ("success", &[
        ("en", "Success"),
        ("zh-CN", "成功"),
        ("zh-TW", "成功"),
        ("ja", "成功"),
        ("ko", "성공"),
        ("de", "Erfolg"),
        ("fr", "Succès"),
        ("es", "Éxito"),
    ]),
    ("loading", &[
        ("en", "Loading..."),
        ("zh-CN", "加载中..."),
        ("zh-TW", "載入中..."),
        ("ja", "読み込み中..."),
        ("ko", "로딩 중..."),
        ("de", "Laden..."),
        ("fr", "Chargement..."),
        ("es", "Cargando..."),
    ]),
];

/// C兼容的国际化API
#[no_mangle]
pub extern "C" fn stadion_i18n_new() -> *mut I18nManager {
    Box::into_raw(Box::new(I18nManager::new()))
}

#[no_mangle]
pub extern "C" fn stadion_i18n_free(i18n: *mut I18nManager) {
    if !i18n.is_null() {
        unsafe { let _ = Box::from_raw(i18n); };
    }
}

#[no_mangle]
pub extern "C" fn stadion_i18n_set_language(i18n: *mut I18nManager, language: *const u8) -> i32 {
    if i18n.is_null() || language.is_null() {
        return -1;
    }
    
    let lang_str = unsafe { core::ffi::CStr::from_ptr(language as *const i8) };
    
    if let Ok(lang) = lang_str.to_str() {
        unsafe {
            (*i18n).set_language(LanguageCode::new(lang));
        }
        0
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_i18n_get_string(i18n: *const I18nManager, key: *const u8) -> *mut u8 {
    if i18n.is_null() || key.is_null() {
        return core::ptr::null_mut();
    }
    
    let key_str = unsafe { core::ffi::CStr::from_ptr(key as *const i8) };
    
    if let Ok(key) = key_str.to_str() {
        if let Some(string) = unsafe { (*i18n).get_string(key) } {
            let c_string = alloc::ffi::CString::new(string).unwrap();
            c_string.into_raw() as *mut u8
        } else {
            core::ptr::null_mut()
        }
    } else {
        core::ptr::null_mut()
    }
}