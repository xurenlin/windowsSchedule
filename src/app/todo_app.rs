use iced::{
    widget::{button, column, container, row, text},
    Alignment, Element, Font, Length, Theme,
};
use iced::executor::Default as Executor; // 导入 executor

use crate::app::views::{add_todo, todo_list, statistics};
use crate::app::components::buttons::{secondary_theme, primary_theme};

// 定义中文字体常量
const FONT_YAHEI: Font = Font::with_name("Microsoft YaHei");

#[derive(Debug, Clone)]
pub enum Message {
    NavigateTo(Page),
    AddTodo(add_todo::Message),
    TodoList(todo_list::Message),
    Statistics(statistics::Message),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    AddTodo,
    TodoList,
    Statistics,
}

#[derive(Debug, Clone)]
pub struct TodoApp {
    current_page: Page,
    add_todo_page: add_todo::AddTodoPage,
    todo_list_page: todo_list::TodoListPage,
    statistics_page: statistics::StatisticsPage,
}

// 改为实现 Application
impl iced::Application for TodoApp {
    type Message = Message;
    type Theme = Theme;
    type Executor = iced::executor::Default;
    type Flags = ();

    fn new(_flags: ()) -> (Self, iced::Task<Message>) {
        (
            Self {
                current_page: Page::TodoList,
                add_todo_page: add_todo::AddTodoPage::new(),
                todo_list_page: todo_list::TodoListPage::new(),
                statistics_page: statistics::StatisticsPage::new(),
            },
            Task::none(),
        )
    }

    fn title(&self) -> String {
        match self.current_page {
            Page::AddTodo => "添加任务 - 待办事项管理器".to_string(),
            Page::TodoList => "任务列表 - 待办事项管理器".to_string(),
            Page::Statistics => "统计信息 - 待办事项管理器".to_string(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NavigateTo(page) => {
                self.current_page = page;
            }
            Message::AddTodo(msg) => {
                let should_refresh = matches!(msg, add_todo::Message::AddTodo);
                self.add_todo_page.update(msg);
                if should_refresh {
                    self.todo_list_page.refresh_data();
                    self.statistics_page.refresh_data();
                }
            }
            Message::TodoList(msg) => {
                let should_refresh = matches!(msg, todo_list::Message::ToggleTodo(_));
                self.todo_list_page.update(msg);
                if should_refresh {
                    self.statistics_page.refresh_data();
                }
            }
            Message::Statistics(msg) => {
                self.statistics_page.update(msg);
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<Message> {
        let navigation = self.view_navigation();
        let content = self.view_content();

        column![navigation, content]
            .spacing(20)
            .padding(20)
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

impl TodoApp {
    fn view_navigation(&self) -> Element<Message> {
        row![
            self.nav_button("📋 任务列表", Page::TodoList),
            self.nav_button("➕ 添加任务", Page::AddTodo),
            self.nav_button("📊 统计信息", Page::Statistics),
        ]
            .spacing(10)
            .into()
    }

    fn nav_button(&self, label: &str, page: Page) -> Element<Message> {
        let is_active = self.current_page == page;

        button(text(label))
            .on_press(Message::NavigateTo(page))
            .style(if is_active {
                secondary_theme()
            } else {
                primary_theme()
            })
            .into()
    }

    fn view_content(&self) -> Element<Message> {
        container(
            match self.current_page {
                Page::AddTodo => self.add_todo_page.view().map(Message::AddTodo),
                Page::TodoList => self.todo_list_page.view().map(Message::TodoList),
                Page::Statistics => self.statistics_page.view().map(Message::Statistics),
            }
        )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}