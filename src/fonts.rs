use iced::Font;

// 常见的中文字体列表，按优先级排序
const CHINESE_FONTS: &[&str] = &[
    "Microsoft YaHei",       // Windows 10/11 默认
    "SimHei",                // Windows 黑体
    "SimSun",                // Windows 宋体
    "KaiTi",                 // Windows 楷体
    "PingFang SC",           // macOS
    "Heiti SC",              // macOS
    "WenQuanYi Micro Hei",   // Linux
    "Noto Sans CJK SC",      // 跨平台
];

// 创建一个支持中文的字体
pub fn chinese_font() -> Font {
    // 尝试加载第一个可用的中文字体
    for &font_name in CHINESE_FONTS {
        // 在实际应用中，你可以在这里添加字体可用性检查
        return Font::with_name(font_name);
    }
    // 回退到默认字体
    Font::default()
}