use iced::{
    widget::{button, Text},
    Color, Theme,
};

/// 次要按钮样式
/// 用于普通操作、取消操作或次要功能的按钮
/// 特点：浅灰色背景，深灰色文字，适合不重要的操作
pub struct SecondaryButton;

/// 实现次要按钮的样式表
impl button::StyleSheet for SecondaryButton {
    type Style = Theme;

    /// 定义按钮的默认（激活）状态外观
    ///
    /// # 参数
    /// - `_style`: 主题样式（未使用）
    ///
    /// # 返回值
    /// 配置好的按钮外观
    fn active(&self, _style: &Self::Style) -> button::Appearance {
        button::Appearance {
            // 浅灰色背景 (RGB: 242, 242, 242)
            background: Some(iced::Background::Color(Color::from_rgb(0.95, 0.95, 0.95))),
            // 灰色边框，宽度1像素，圆角5像素
            border: iced::Border {
                color: Color::from_rgb(0.7, 0.7, 0.7),  // 中灰色边框
                width: 1.0,
                radius: 5.0.into(),  // 5像素圆角
            },
            // 深灰色文字，确保在浅色背景上清晰可读
            text_color: Color::from_rgb(0.2, 0.2, 0.2),
            ..Default::default()  // 其他属性使用默认值
        }
    }

    /// 定义按钮的悬停状态外观
    /// 当鼠标悬停在按钮上时触发
    ///
    /// # 参数
    /// - `style`: 主题样式
    ///
    /// # 返回值
    /// 悬停状态的按钮外观（背景色变深）
    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            // 悬停时背景色稍微变深 (RGB: 230, 230, 230)
            background: Some(iced::Background::Color(Color::from_rgb(0.9, 0.9, 0.9))),
            ..active  // 保持其他属性与激活状态相同
        }
    }
}

/// 主要按钮样式
/// 用于主要操作、确认操作或重要功能的按钮
/// 特点：蓝色背景，白色文字，适合主要操作
pub struct PrimaryButton;

/// 实现主要按钮的样式表
impl button::StyleSheet for PrimaryButton {
    type Style = Theme;

    /// 定义主要按钮的默认（激活）状态外观
    ///
    /// # 参数
    /// - `_style`: 主题样式（未使用）
    ///
    /// # 返回值
    /// 配置好的主要按钮外观
    fn active(&self, _style: &Self::Style) -> button::Appearance {
        button::Appearance {
            // 蓝色背景 (RGB: 0, 120, 200) - 专业且引人注目
            background: Some(iced::Background::Color(Color::from_rgb(0.0, 0.47, 0.78))),
            // 深蓝色边框，与背景色协调
            border: iced::Border {
                color: Color::from_rgb(0.0, 0.35, 0.65),  // 稍深的蓝色边框
                width: 1.0,
                radius: 5.0.into(),  // 5像素圆角
            },
            // 白色文字，在蓝色背景上提供高对比度
            text_color: Color::WHITE,
            ..Default::default()  // 其他属性使用默认值
        }
    }

    /// 定义主要按钮的悬停状态外观
    ///
    /// # 参数
    /// - `style`: 主题样式
    ///
    /// # 返回值
    /// 悬停状态的按钮外观（背景色变深）
    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            // 悬停时使用稍深的蓝色 (RGB: 0, 102, 179)
            background: Some(iced::Background::Color(Color::from_rgb(0.0, 0.4, 0.7))),
            ..active  // 保持其他属性不变
        }
    }

    /// 定义主要按钮的按下状态外观
    /// 当按钮被点击时触发
    ///
    /// # 参数
    /// - `style`: 主题样式
    ///
    /// # 返回值
    /// 按下状态的按钮外观（背景色更深）
    fn pressed(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            // 按下时使用更深的蓝色 (RGB: 0, 77, 153)
            background: Some(iced::Background::Color(Color::from_rgb(0.0, 0.3, 0.6))),
            ..active  // 保持其他属性不变
        }
    }
}

/// 危险按钮样式
/// 用于删除、取消或其他危险操作的按钮
/// 特点：红色背景，白色文字，警示用户谨慎操作
pub struct DangerButton;

/// 实现危险按钮的样式表
impl button::StyleSheet for DangerButton {
    type Style = Theme;

    /// 定义危险按钮的默认（激活）状态外观
    ///
    /// # 参数
    /// - `_style`: 主题样式（未使用）
    ///
    /// # 返回值
    /// 配置好的危险按钮外观
    fn active(&self, _style: &Self::Style) -> button::Appearance {
        button::Appearance {
            // 红色背景 (RGB: 230, 51, 51) - 警示色
            background: Some(iced::Background::Color(Color::from_rgb(0.9, 0.2, 0.2))),
            // 深红色边框，与背景色协调
            border: iced::Border {
                color: Color::from_rgb(0.7, 0.1, 0.1),  // 稍深的红色边框
                width: 1.0,
                radius: 5.0.into(),  // 5像素圆角
            },
            // 白色文字，在红色背景上提供高对比度
            text_color: Color::WHITE,
            ..Default::default()  // 其他属性使用默认值
        }
    }

    /// 定义危险按钮的悬停状态外观
    ///
    /// # 参数
    /// - `style`: 主题样式
    ///
    /// # 返回值
    /// 悬停状态的按钮外观（背景色变深）
    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            // 悬停时使用稍深的红色 (RGB: 217, 38, 38)
            background: Some(iced::Background::Color(Color::from_rgb(0.85, 0.15, 0.15))),
            ..active  // 保持其他属性不变
        }
    }

    /// 定义危险按钮的按下状态外观
    ///
    /// # 参数
    /// - `style`: 主题样式
    ///
    /// # 返回值
    /// 按下状态的按钮外观（背景色更深）
    fn pressed(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            // 按下时使用更深的红色 (RGB: 204, 26, 26)
            background: Some(iced::Background::Color(Color::from_rgb(0.8, 0.1, 0.1))),
            ..active  // 保持其他属性不变
        }
    }
}

// ============================================================================
// 主题函数
// ============================================================================

/// 创建次要按钮主题
///
/// # 返回值
/// 包装好的次要按钮主题，可直接应用于按钮组件
pub fn secondary_theme() -> iced::theme::Button {
    iced::theme::Button::Custom(Box::new(SecondaryButton))
}

/// 创建主要按钮主题
///
/// # 返回值
/// 包装好的主要按钮主题，可直接应用于按钮组件
pub fn primary_theme() -> iced::theme::Button {
    iced::theme::Button::Custom(Box::new(PrimaryButton))
}

/// 创建危险按钮主题
///
/// # 返回值
/// 包装好的危险按钮主题，可直接应用于按钮组件
pub fn danger_theme() -> iced::theme::Button {
    iced::theme::Button::Custom(Box::new(DangerButton))
}

// ============================================================================
// 便捷按钮构建函数
// ============================================================================

/// 创建具有次要样式的按钮
///
/// # 类型参数
/// - `Message`: 按钮点击时发送的消息类型
///
/// # 参数
/// - `label`: 按钮上显示的文本
///
/// # 返回值
/// 配置好样式的次要按钮
pub fn secondary_button<'a, Message: Clone>(
    label: &'a str,
) -> iced::widget::Button<'a, Message> {
    button(Text::new(label)).style(secondary_theme())
}

/// 创建具有主要样式的按钮
///
/// # 类型参数
/// - `Message`: 按钮点击时发送的消息类型
///
/// # 参数
/// - `label`: 按钮上显示的文本
///
/// # 返回值
/// 配置好样式的主要按钮
pub fn primary_button<'a, Message: Clone>(
    label: &'a str,
) -> iced::widget::Button<'a, Message> {
    button(Text::new(label)).style(primary_theme())
}

/// 创建具有危险样式的按钮
///
/// # 类型参数
/// - `Message`: 按钮点击时发送的消息类型
///
/// # 参数
/// - `label`: 按钮上显示的文本
///
/// # 返回值
/// 配置好样式的危险按钮
pub fn danger_button<'a, Message: Clone>(
    label: &'a str,
) -> iced::widget::Button<'a, Message> {
    button(Text::new(label)).style(danger_theme())
}