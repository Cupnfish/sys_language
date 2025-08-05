//! 跨平台系统语言检测库
//!
//! 这个库提供了检测系统默认语言的功能，并支持从可选语言列表中选择最佳匹配，
//! 如果没有匹配则使用回退语言。
//!
//! # 示例
//!
//! ```rust
//! use sys_language::LanguageDetector;
//!
//! let detector = LanguageDetector::new()
//!     .with_preferred_languages(&["zh-CN", "en-US"])
//!     .with_fallback("en-US");
//!
//! let language = detector.detect();
//! println!("检测到的语言: {}", language);
//! ```

/// 语言代码结构体
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
    code: String,
}

impl Language {
    /// 创建新的语言代码
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_string(),
        }
    }

    /// 获取语言代码字符串
    pub fn as_str(&self) -> &str {
        &self.code
    }

    /// 获取主要语言部分（例如 "zh-CN" -> "zh"）
    pub fn primary_language(&self) -> &str {
        self.code.split('-').next().unwrap_or(&self.code)
    }

    /// 获取地区部分（例如 "zh-CN" -> "CN"）
    pub fn region(&self) -> Option<&str> {
        self.code.split('-').nth(1)
    }

    /// 检查是否与另一个语言代码匹配
    /// 支持精确匹配和主要语言匹配
    pub fn matches(&self, other: &str) -> bool {
        if self.code == other {
            return true;
        }

        let other_lang = Language::new(other);
        self.primary_language() == other_lang.primary_language()
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code)
    }
}

/// 语言检测器
pub struct LanguageDetector {
    preferred_languages: Vec<String>,
    fallback: String,
}

impl LanguageDetector {
    /// 创建新的语言检测器
    pub fn new() -> Self {
        Self {
            preferred_languages: Vec::new(),
            fallback: "en-US".to_string(),
        }
    }

    /// 设置首选语言列表
    pub fn with_preferred_languages(mut self, languages: &[&str]) -> Self {
        self.preferred_languages = languages.iter().map(|s| s.to_string()).collect();
        self
    }

    /// 设置回退语言
    pub fn with_fallback(mut self, fallback: &str) -> Self {
        self.fallback = fallback.to_string();
        self
    }

    /// 获取首选语言列表
    pub fn preferred_languages(&self) -> &[String] {
        &self.preferred_languages
    }

    /// 获取回退语言
    pub fn fallback(&self) -> &str {
        &self.fallback
    }

    /// 检测并返回最佳语言
    pub fn detect(&self) -> Language {
        let system_lang = Self::get_system_language();

        // 首先检查系统语言是否在首选列表中
        for preferred in &self.preferred_languages {
            if system_lang.matches(preferred) {
                return Language::new(preferred);
            }
        }

        // 检查系统语言的主要部分是否在首选列表中
        let system_primary = system_lang.primary_language();
        for preferred in &self.preferred_languages {
            let preferred_lang = Language::new(preferred);
            if preferred_lang.primary_language() == system_primary {
                return Language::new(preferred);
            }
        }

        // 如果首选列表不为空，使用第一个首选语言
        if !self.preferred_languages.is_empty() {
            return Language::new(&self.preferred_languages[0]);
        }

        // 最后使用回退语言
        Language::new(&self.fallback)
    }

    /// 获取系统语言（跨平台实现）
    fn get_system_language() -> Language {
        #[cfg(target_os = "windows")]
        {
            Self::get_windows_language()
        }

        #[cfg(target_os = "macos")]
        {
            Self::get_macos_language()
        }

        #[cfg(target_os = "linux")]
        {
            Self::get_linux_language()
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            Language::new("en-US")
        }
    }

    #[cfg(target_os = "windows")]
    fn get_windows_language() -> Language {
        use windows_sys::Win32::Globalization::*;

        unsafe {
            let mut locale_name: [u16; 85] = [0; 85];
            let result =
                GetUserDefaultLocaleName(locale_name.as_mut_ptr(), locale_name.len() as i32);

            if result > 0 {
                if let Some(name) = Self::wstring_to_string(&locale_name) {
                    // 转换Windows语言格式为标准格式
                    let converted = Self::convert_windows_locale_format(&name);
                    return Language::new(&converted);
                }
            }
        }

        Language::new("en-US")
    }

    #[cfg(target_os = "windows")]
    unsafe fn wstring_to_string(wstr: &[u16]) -> Option<String> {
        if let Some(null_pos) = wstr.iter().position(|&c| c == 0) {
            let slice = &wstr[..null_pos];
            String::from_utf16(slice).ok()
        } else {
            String::from_utf16(wstr).ok()
        }
    }

    #[cfg(target_os = "windows")]
    fn convert_windows_locale_format(windows_locale: &str) -> String {
        // Windows使用的语言代码格式可能不同，转换为标准格式
        match windows_locale {
            "zh-CN" => "zh-CN".to_string(),
            "zh-TW" => "zh-TW".to_string(),
            "ja-JP" => "ja".to_string(),
            "ko-KR" => "ko".to_string(),
            "en-US" => "en-US".to_string(),
            "en-GB" => "en-GB".to_string(),
            "fr-FR" => "fr".to_string(),
            "de-DE" => "de".to_string(),
            "es-ES" => "es".to_string(),
            "it-IT" => "it".to_string(),
            "pt-BR" => "pt-BR".to_string(),
            "pt-PT" => "pt-PT".to_string(),
            "ru-RU" => "ru".to_string(),
            _ => {
                // 尝试直接转换格式
                windows_locale.replace('_', "-")
            }
        }
    }

    #[cfg(target_os = "macos")]
    fn get_macos_language() -> Language {
        // 在macOS上，我们可以从环境变量读取，或者使用Cocoa API
        // 这里使用环境变量的简化版本
        std::env::var("LANG")
            .or_else(|_e| std::env::var("LC_ALL"))
            .or_else(|_e| std::env::var("LC_CTYPE"))
            .map(|lang| {
                let lang = lang.split('.').next().unwrap_or(&lang);
                lang.replace('_', "-")
            })
            .map(Language::new)
            .unwrap_or_else(|_e| Language::new("en-US"))
    }

    #[cfg(target_os = "linux")]
    fn get_linux_language() -> Language {
        // 在Linux上，从环境变量读取语言设置
        std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .or_else(|_e| std::env::var("LANGUAGE"))
            .map(|lang| {
                // 处理可能的语言列表格式（如 "en_US:en_GB:en"）
                if let Some(first_lang) = lang.split(':').next() {
                    let lang = first_lang.split('.').next().unwrap_or(first_lang);
                    lang.replace('_', "-")
                } else {
                    lang.replace('_', "-")
                }
            })
            .map(|lang| Language::new(&lang))
            .unwrap_or_else(|_e| Language::new("en-US"))
    }
}

impl Default for LanguageDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// 便捷函数：快速检测系统语言
pub fn detect_system_language() -> Language {
    LanguageDetector::new().detect()
}

/// 便捷函数：检测语言，支持首选语言和回退
pub fn detect_language_with_options(preferred: &[&str], fallback: &str) -> Language {
    LanguageDetector::new()
        .with_preferred_languages(preferred)
        .with_fallback(fallback)
        .detect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_creation() {
        let lang = Language::new("zh-CN");
        assert_eq!(lang.as_str(), "zh-CN");
        assert_eq!(lang.primary_language(), "zh");
        assert_eq!(lang.region(), Some("CN"));
    }

    #[test]
    fn test_language_matching() {
        let lang = Language::new("zh-CN");
        assert!(lang.matches("zh-CN"));
        assert!(lang.matches("zh"));
        assert!(!lang.matches("en-US"));
    }

    #[test]
    fn test_language_detector_creation() {
        let detector = LanguageDetector::new()
            .with_preferred_languages(&["zh-CN", "en-US"])
            .with_fallback("en-US");

        assert_eq!(detector.preferred_languages, vec!["zh-CN", "en-US"]);
        assert_eq!(detector.fallback, "en-US");
    }

    #[test]
    fn test_detector_default() {
        let detector = LanguageDetector::default();
        assert!(detector.preferred_languages.is_empty());
        assert_eq!(detector.fallback, "en-US");
    }

    #[test]
    fn test_convenience_functions() {
        let lang1 = detect_system_language();
        let lang2 = detect_language_with_options(&["zh-CN", "en-US"], "en-US");

        // 这些函数应该返回有效的Language对象
        assert!(!lang1.as_str().is_empty());
        assert!(!lang2.as_str().is_empty());
    }
}
