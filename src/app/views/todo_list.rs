use iced::{
    widget::{button, checkbox, column, container, row, scrollable,Column, text, text_input},
    Alignment, Element, Length,
};
use crate::app::components::buttons::{secondary_theme, primary_theme, danger_theme};
pub use crate::models::todo::{Todo, Priority};

#[derive(Debug, Clone)]
pub enum Message {
    SearchChanged(String),
    FilterChanged(Filter),
    ToggleTodo(u32),
    DeleteTodo(u32),
    EditTodo(u32),
    Refresh,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    All,
    Active,
    Completed,
}

#[derive(Debug, Clone)]
pub struct TodoListPage {
    pub todos: Vec<Todo>,
    pub search_text: String,
    pub current_filter: Filter,
}

impl TodoListPage {
    pub fn new() -> Self {
        // TODO: 从controller加载初始数据
        Self {
            todos: vec![],
            search_text: String::new(),
            current_filter: Filter::All,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::SearchChanged(text) => {
                self.search_text = text;
            }
            Message::FilterChanged(filter) => {
                self.current_filter = filter;
            }
            Message::ToggleTodo(id) => {
                if let Some(todo) = self.todos.iter_mut().find(|t| t.id == id) {
                    todo.completed = !todo.completed;
                    // TODO: 调用controller更新状态
                }
            }
            Message::DeleteTodo(id) => {
                self.todos.retain(|todo| todo.id != id);
                // TODO: 调用controller删除任务
            }
            Message::EditTodo(id) => {
                // TODO: 跳转到编辑页面或打开编辑对话框
                println!("编辑任务: {}", id);
            }
            Message::Refresh => {
                // TODO: 从controller重新加载数据
                println!("刷新数据");
                self.load_sample_data();
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let header = container(
            text("📋 任务列表")
                .size(24)
        )
            .width(Length::Fill)
            .center_x();

        let controls = self.view_controls();
        let todo_list = self.view_todo_list();

        column![
            header,
            controls,
            todo_list,
        ]
            .spacing(20)
            .into()
    }

    pub fn refresh_data(&mut self) {
        // TODO: 从controller重新加载数据
        self.load_sample_data();
    }

    fn view_controls(&self) -> Element<Message> {
        let search_input = text_input("🔍 搜索任务...", &self.search_text)
            .on_input(Message::SearchChanged)
            .padding(10)
            .size(14)
            .width(Length::FillPortion(2));

        let filter_buttons = row![
            self.filter_button("全部", Filter::All),
            self.filter_button("进行中", Filter::Active),
            self.filter_button("已完成", Filter::Completed),
        ]
            .spacing(5);

        let refresh_button = button("🔄 刷新")
            .on_press(Message::Refresh)
            .style(secondary_theme());

        row![
            search_input,
            filter_buttons,
            refresh_button,
        ]
            .spacing(15)
            .align_items(Alignment::Center)
            .into()
    }

    fn view_todo_list(&self) -> Element<Message> {
        let filtered_todos = self.get_filtered_todos();

        if filtered_todos.is_empty() {
            return container(
                column![
                    text("🎉").size(48),
                    text("没有找到任务！").size(20),
                    button("点击刷新")
                        .on_press(Message::Refresh)
                        .style(secondary_theme()),
                ]
                    .spacing(10)
                    .align_items(Alignment::Center),
            )
                .width(Length::Fill)
                .height(Length::Fixed(200.0))
                .center_x()
                .center_y()
                .into();
        }

        scrollable(
            Column::with_children(
                filtered_todos
                    .iter()
                    .map(|todo| self.view_todo_item(todo))
                    .collect::<Vec<Element<Message>>>(),
            )
                .spacing(10),
        )
            .height(Length::Fill)
            .into()
    }

    fn view_todo_item(&self, todo: &Todo) -> Element<Message> {
        let priority_icon = match todo.priority {
            Priority::High => "🔥",
            Priority::Medium => "⭐",
            Priority::Low => "📝",
        };

        // 复制 id 到局部变量
        let todo_id = todo.id;

        container(
            column![
            row![
                checkbox("", todo.completed)
                    .on_toggle(move |_| Message::ToggleTodo(todo_id))  // 使用复制的 id
                    .size(18),
                text(&todo.title)
                    .size(16)
                    .width(Length::Fill),
                text(priority_icon),
                button("✏️").on_press(Message::EditTodo(todo_id)),  // 使用复制的 id
                button("🗑️")
                    .on_press(Message::DeleteTodo(todo_id))  // 使用复制的 id
                    .style(danger_theme()),
            ]
            .spacing(10)
            .align_items(Alignment::Center),
            if !todo.description.is_empty() {
                container(
                    text(&todo.description)
                        .size(14)
                )
                .padding([0, 0, 0, 30])
            } else {
                container(text(""))
            },
        ]
                .spacing(5),
        )
            .style(container_styles::bordered_box)
            .padding(15)
            .into()
    }

    fn filter_button(&self, label: &str, filter: Filter) -> Element<Message> {
        let is_selected = self.current_filter == filter;

        button(text(label))
            .on_press(Message::FilterChanged(filter))
            .padding(8)
            .style(if is_selected {
                primary_theme()
            } else {
                secondary_theme()
            })
            .into()
    }

    fn get_filtered_todos(&self) -> Vec<&Todo> {
        let filtered = match self.current_filter {
            Filter::All => self.todos.iter().collect(),
            Filter::Active => self.todos.iter().filter(|todo| !todo.completed).collect(),
            Filter::Completed => self.todos.iter().filter(|todo| todo.completed).collect(),
        };

        if self.search_text.is_empty() {
            filtered
        } else {
            filtered
                .into_iter()
                .filter(|todo| {
                    todo.title.to_lowercase().contains(&self.search_text.to_lowercase()) ||
                        todo.description.to_lowercase().contains(&self.search_text.to_lowercase())
                })
                .collect()
        }
    }

    fn load_sample_data(&mut self) {
        // 临时示例数据
        self.todos = vec![
            Todo {
                id: 1,
                title: "学习Rust语言".to_string(),
                description: "完成Iced GUI框架的学习".to_string(),
                completed: false,
                priority: Priority::High,
                created_at: "2024-01-01".to_string(),
            },
            Todo {
                id: 2,
                title: "购买生活用品".to_string(),
                description: "牛奶、面包、水果".to_string(),
                completed: true,
                priority: Priority::Medium,
                created_at: "2024-01-02".to_string(),
            },
        ];
    }
}

mod container_styles {
    use iced::{Background, Color, Theme};
    use iced::widget::container;

    pub fn bordered_box(theme: &Theme) -> container::Appearance {
        let palette = theme.extended_palette();

        container::Appearance {
            background: Some(Background::Color(Color::from_rgb(0.8, 1.0, 0.8))),
            // 对于较新版本的 Iced，使用 border.radius
            border: iced::Border {
                radius: 8.0.into(),
                width: 1.0,
                color: palette.background.strong.color,
            },
            ..Default::default()
        }
    }
}