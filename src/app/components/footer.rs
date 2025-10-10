use iced::widget::{container, text};
use iced::{Element, Length};

pub fn footer() -> Element<'static, ()> {
    container(
        text("© 2024 待办事项系统")
            .size(12)
    )
        .width(Length::Fill)
        .center_x()
        .into()
}