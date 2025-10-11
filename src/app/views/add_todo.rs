use iced::{
    widget::{button, column, container, row, text, text_input},
    Alignment, Element, Length,
};


use crate::app::components::buttons::{secondary_theme, primary_theme};

#[derive(Debug, Clone)]
pub enum Message {
    TitleChanged(String),
    DescriptionChanged(String),
    PriorityChanged(Priority),
    AddTodo,
    ClearForm,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct AddTodoPage {
    pub title: String,
    pub description: String,
    pub selected_priority: Priority,
    pub last_added_id: Option<u32>,
    pub error_message: Option<String>,
}

impl AddTodoPage {
    pub fn new() -> Self {
        Self {
            title: String::new(),
            description: String::new(),
            selected_priority: Priority::Medium,
            last_added_id: None,
            error_message: None,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::TitleChanged(title) => {
                self.title = title;
                self.error_message = None;
            }
            Message::DescriptionChanged(description) => {
                self.description = description;
            }
            Message::PriorityChanged(priority) => {
                self.selected_priority = priority;
            }
            Message::AddTodo => {
                if self.title.trim().is_empty() {
                    self.error_message = Some("任务标题不能为空".to_string());
                    return;
                }

                // TODO: 调用controller接口添加任务
                println!("添加任务: {}, 优先级: {:?}", self.title, self.selected_priority);

                // 模拟添加成功
                self.last_added_id = Some(1);
                self.clear_form();
                self.error_message = None;
            }
            Message::ClearForm => {
                self.clear_form();
                self.error_message = None;
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let header = container(
            text("➕ 添加新任务")
                .size(24)
        )
            .width(Length::Fill)
            .center_x();

        let form = self.view_form();
        let actions = self.view_actions();

        column![
            header,
            form,
            actions,
        ]
            .spacing(20)
            .align_items(Alignment::Center)
            .into()
    }

    fn view_form(&self) -> Element<Message> {
        let title_input = column![
            text("任务标题").size(16),
            text_input("输入任务标题...", &self.title)
                .on_input(Message::TitleChanged)
                .padding(10)
                .size(16),
        ]
            .spacing(5)
            .width(Length::Fixed(400.0));

        let description_input = column![
            text("任务描述").size(16),
            text_input("输入任务描述（可选）...", &self.description)
                .on_input(Message::DescriptionChanged)
                .padding(10)
                .size(16),
        ]
            .spacing(5)
            .width(Length::Fixed(400.0));

        let priority_selector = self.view_priority_selector();

        column![
            title_input,
            description_input,
            priority_selector,
        ]
            .spacing(15)
            .into()
    }

    fn view_priority_selector(&self) -> Element<Message> {
        row![
            text("优先级:").size(16),
            self.priority_button("📝 低", Priority::Low),
            self.priority_button("⭐ 中", Priority::Medium),
            self.priority_button("🔥 高", Priority::High),
        ]
            .spacing(10)
            .align_items(Alignment::Center)
            .into()
    }

    fn view_actions(&self) -> Element<Message> {
        if let Some(error) = &self.error_message {
            return container(
                column![
                    container(
                        text(error)
                            .size(14)
                    )
                    .style(container_styles::error),
                    self.action_buttons(),
                ]
                    .spacing(10)
            )
                .into();
        }

        if let Some(id) = self.last_added_id {
            return container(
                column![
                    container(
                        text(format!("✅ 任务添加成功! ID: {}", id))
                            .size(14)
                    )
                    .style(container_styles::success),
                    self.action_buttons(),
                ]
                    .spacing(10)
            )
                .into();
        }

        self.action_buttons()
    }

    fn action_buttons(&self) -> Element<Message> {
        row![
            button(
                text("🗑️ 清空")
            )
            .on_press(Message::ClearForm)
            .padding(10)
            .style(secondary_theme()),

            button(
                text("✅ 添加任务")
            )
            .on_press(Message::AddTodo)
            .padding(10)
            .style(if self.title.trim().is_empty() {
                secondary_theme()
            } else {
                primary_theme()
            }),
        ]
            .spacing(10)
            .into()
    }

    fn priority_button(&self, label: &str, priority: Priority) -> Element<Message> {
        let is_selected = self.selected_priority == priority;

        button(text(label))
            .on_press(Message::PriorityChanged(priority))
            .padding(8)
            .style(if is_selected {
                primary_theme()
            } else {
                secondary_theme()
            })
            .into()
    }

    fn clear_form(&mut self) {
        self.title.clear();
        self.description.clear();
        self.selected_priority = Priority::Medium;
    }
}

mod container_styles {
    use iced::{Background, Color, Theme};
    use iced::widget::container;

    pub fn error(_theme: &Theme) -> container::Appearance {
        container::Appearance {
            background: Some(Background::Color(Color::from_rgb(1.0, 0.8, 0.8))),
            // 对于较新版本的 Iced，使用 border.radius
            border: iced::Border {
                radius: 8.0.into(),
                width: 1.0,
                color: Color::from_rgb(1.0, 0.3, 0.3),
            },
            ..Default::default()
        }
    }

    pub fn success(_theme: &Theme) -> container::Appearance {
        container::Appearance {
            background: Some(Background::Color(Color::from_rgb(0.8, 1.0, 0.8))),
            // 对于较新版本的 Iced，使用 border.radius
            border: iced::Border {
                radius: 8.0.into(),
                width: 1.0,
                color: Color::from_rgb(0.3, 1.0, 0.3),
            },
            ..Default::default()
        }
    }
}