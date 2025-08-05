//! 基本使用示例
//!
//! 这个示例演示了 sys_language 库的基本使用方法

use sys_language::{
    Language, LanguageDetector, detect_language_with_options, detect_system_language,
};

fn main() {
    println!("=== 系统语言检测示例 ===\n");

    // 示例 1: 简单检测系统语言
    println!("1. 检测系统默认语言:");
    let system_lang = detect_system_language();
    println!("   系统语言: {}", system_lang);
    println!("   主要语言: {}", system_lang.primary_language());
    if let Some(region) = system_lang.region() {
        println!("   地区: {}", region);
    }
    println!();

    // 示例 2: 使用语言检测器，设置首选语言和回退
    println!("2. 使用语言检测器:");
    let detector = LanguageDetector::new()
        .with_preferred_languages(&["zh-CN", "zh-TW", "en-US"])
        .with_fallback("en-US");

    let detected_lang = detector.detect();
    println!("   检测到的语言: {}", detected_lang);
    println!("   首选语言列表: {:?}", detector.preferred_languages());
    println!("   回退语言: {}", detector.fallback());
    println!();

    // 示例 3: 测试不同情况下的语言匹配
    println!("3. 测试语言匹配逻辑:");

    // 情况 1: 系统语言是中文，首选语言包含中文
    let test_case1 = LanguageDetector::new()
        .with_preferred_languages(&["zh-CN", "en-US"])
        .with_fallback("en-US");

    let result1 = test_case1.detect();
    println!("   情况 1 (首选: zh-CN, en-US): {}", result1);

    // 情况 2: 系统语言是英文，首选语言不包含英文
    let test_case2 = LanguageDetector::new()
        .with_preferred_languages(&["zh-CN", "ja-JP"])
        .with_fallback("zh-CN");

    let result2 = test_case2.detect();
    println!("   情况 2 (首选: zh-CN, ja-JP): {}", result2);

    // 情况 3: 没有设置首选语言，使用回退
    let test_case3 = LanguageDetector::new().with_fallback("fr-FR");

    let result3 = test_case3.detect();
    println!("   情况 3 (无首选语言): {}", result3);
    println!();

    // 示例 4: 使用便捷函数
    println!("4. 使用便捷函数:");
    let preferred = ["de-DE", "fr-FR", "es-ES"];
    let fallback = "en-US";
    let lang = detect_language_with_options(&preferred, fallback);
    println!("   首选: {:?}, 回退: {}", preferred, fallback);
    println!("   检测结果: {}", lang);
    println!();

    // 示例 5: 语言匹配演示
    println!("5. 语言匹配规则演示:");
    let lang = sys_language::Language::new("zh-CN");

    let test_cases = vec![
        "zh-CN", // 精确匹配
        "zh",    // 主要语言匹配
        "zh-TW", // 相同主要语言
        "en-US", // 不匹配
    ];

    for test_case in test_cases {
        let matches = lang.matches(test_case);
        println!("   'zh-CN' 匹配 '{}'? {}", test_case, matches);
    }

    println!("\n=== 示例结束 ===");
}
