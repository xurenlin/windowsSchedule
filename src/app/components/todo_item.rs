use iced::widget::{checkbox, container, row, text};
use iced::{Alignment, Element, Length};

use crate::models::todo::Todo;

pub fn todo_item(todo: &Todo) -> Element<'static, ()> {
    let status = if todo.completed { "✅" } else { "⏳" };

    container(
        row![
            text(status),
            text(&todo.title),
        ]
            .spacing(10)
            .align_items(Alignment::Center),
    )
        .padding(10)
        .into()
}