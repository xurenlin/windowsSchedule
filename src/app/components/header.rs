use iced::widget::{container, text};
use iced::{Element, Length};

pub fn header() -> Element<'static, ()> {
    container(
        text("📝 待办事项管理器")
            .size(24)
    )
        .width(Length::Fill)
        .center_x()
        .into()
}