use iced::{
    widget::{button, Text},
    Color, Theme,
};

// 次要按钮样式
pub struct SecondaryButton;

impl button::StyleSheet for SecondaryButton {
    type Style = Theme;

    fn active(&self, _style: &Self::Style) -> button::Appearance {
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.95, 0.95, 0.95))),
            border: iced::Border {
                color: Color::from_rgb(0.7, 0.7, 0.7),
                width: 1.0,
                radius: 5.0.into(),
            },
            text_color: Color::from_rgb(0.2, 0.2, 0.2),
            ..Default::default()
        }
    }

    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.9, 0.9, 0.9))),
            ..active
        }
    }
}

// 主要按钮样式
pub struct PrimaryButton;

impl button::StyleSheet for PrimaryButton {
    type Style = Theme;

    fn active(&self, _style: &Self::Style) -> button::Appearance {
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.0, 0.47, 0.78))),
            border: iced::Border {
                color: Color::from_rgb(0.0, 0.35, 0.65),
                width: 1.0,
                radius: 5.0.into(),
            },
            text_color: Color::WHITE,
            ..Default::default()
        }
    }

    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.0, 0.4, 0.7))),
            ..active
        }
    }

    fn pressed(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.0, 0.3, 0.6))),
            ..active
        }
    }
}

// 危险按钮样式
pub struct DangerButton;

impl button::StyleSheet for DangerButton {
    type Style = Theme;

    fn active(&self, _style: &Self::Style) -> button::Appearance {
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.9, 0.2, 0.2))),
            border: iced::Border {
                color: Color::from_rgb(0.7, 0.1, 0.1),
                width: 1.0,
                radius: 5.0.into(),
            },
            text_color: Color::WHITE,
            ..Default::default()
        }
    }

    fn hovered(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.85, 0.15, 0.15))),
            ..active
        }
    }

    fn pressed(&self, style: &Self::Style) -> button::Appearance {
        let active = self.active(style);
        button::Appearance {
            background: Some(iced::Background::Color(Color::from_rgb(0.8, 0.1, 0.1))),
            ..active
        }
    }
}

// 主题函数
pub fn secondary_theme() -> iced::theme::Button {
    iced::theme::Button::Custom(Box::new(SecondaryButton))
}

pub fn primary_theme() -> iced::theme::Button {
    iced::theme::Button::Custom(Box::new(PrimaryButton))
}

pub fn danger_theme() -> iced::theme::Button {
    iced::theme::Button::Custom(Box::new(DangerButton))
}

// 按钮构建函数
pub fn secondary_button<'a, Message: Clone>(
    label: &'a str,
) -> iced::widget::Button<'a, Message> {
    button(Text::new(label)).style(secondary_theme())
}

pub fn primary_button<'a, Message: Clone>(
    label: &'a str,
) -> iced::widget::Button<'a, Message> {
    button(Text::new(label)).style(primary_theme())
}

pub fn danger_button<'a, Message: Clone>(
    label: &'a str,
) -> iced::widget::Button<'a, Message> {
    button(Text::new(label)).style(danger_theme())
}