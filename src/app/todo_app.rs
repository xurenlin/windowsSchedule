use iced::{
    widget::{button, column, container, row, text},
    Alignment, Element, Length, Sandbox,
};

use crate::app::views::{add_todo, todo_list, statistics};
use crate::app::components::buttons::{secondary_theme, primary_theme};

/// 主应用的消息枚举
/// 包含导航消息和各子页面的消息
#[derive(Debug, Clone)]
pub enum Message {
    /// 导航到指定页面
    NavigateTo(Page),

    /// 添加任务页面的消息
    AddTodo(add_todo::Message),

    /// 任务列表页面的消息
    TodoList(todo_list::Message),

    /// 统计信息页面的消息
    Statistics(statistics::Message),
}

/// 应用页面枚举
/// 定义应用中的三个主要页面
#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    /// 添加任务页面
    AddTodo,

    /// 任务列表页面
    TodoList,

    /// 统计信息页面
    Statistics,
}

/// 主应用结构体
/// 管理当前页面状态和各子页面实例
#[derive(Debug, Clone)]
pub struct TodoApp {
    /// 当前活动的页面
    current_page: Page,

    /// 添加任务页面实例
    add_todo_page: add_todo::AddTodoPage,

    /// 任务列表页面实例
    todo_list_page: todo_list::TodoListPage,

    /// 统计信息页面实例
    statistics_page: statistics::StatisticsPage,
}

impl Sandbox for TodoApp {
    type Message = Message;

    /// 创建新的应用实例
    /// 初始化各页面并将任务列表设为默认页面
    fn new() -> Self {
        Self {
            current_page: Page::TodoList,
            add_todo_page: add_todo::AddTodoPage::new(),
            todo_list_page: todo_list::TodoListPage::new(),
            statistics_page: statistics::StatisticsPage::new(),
        }
    }

    /// 获取当前页面的标题
    /// 根据当前页面返回相应的窗口标题
    fn title(&self) -> String {
        match self.current_page {
            Page::AddTodo => "添加任务 - 待办事项管理器".to_string(),
            Page::TodoList => "任务列表 - 待办事项管理器".to_string(),
            Page::Statistics => "统计信息 - 待办事项管理器".to_string(),
        }
    }

    /// 处理应用消息
    /// 根据消息类型更新应用状态
    fn update(&mut self, message: Message) {
        match message {
            // 导航消息：切换到指定页面
            Message::NavigateTo(page) => {
                self.current_page = page;
            }

            // 添加任务页面消息
            Message::AddTodo(msg) => {
                // 检查是否需要刷新其他页面的数据
                let should_refresh = matches!(msg, add_todo::Message::AddTodo);

                // 更新添加任务页面
                self.add_todo_page.update(msg);

                // 如果添加了新任务，刷新任务列表和统计页面
                if should_refresh {
                    self.todo_list_page.refresh_data();
                    self.statistics_page.refresh_data();
                }
            }

            // 任务列表页面消息
            Message::TodoList(msg) => {
                // 检查是否需要刷新统计页面
                let should_refresh = matches!(msg, todo_list::Message::ToggleTodo(_));

                // 更新任务列表页面
                self.todo_list_page.update(msg);

                // 如果任务状态发生变化，刷新统计页面
                if should_refresh {
                    self.statistics_page.refresh_data();
                }
            }

            // 统计信息页面消息
            Message::Statistics(msg) => {
                // 更新统计信息页面
                self.statistics_page.update(msg);
            }
        }
    }

    /// 渲染应用界面
    /// 构建包含导航栏和内容区域的整体布局
    fn view(&self) -> Element<Message> {
        // 顶部导航栏
        let navigation = self.view_navigation();

        // 主要内容区域（当前页面）
        let content = self.view_content();

        // 垂直排列导航栏和内容
        column![navigation, content]
            .spacing(20)
            .padding(20)
            .into()
    }

    /// 获取应用主题
    /// 返回应用的视觉主题（深色主题）
    fn theme(&self) -> iced::Theme {
        iced::Theme::Dark
    }
}

impl TodoApp {
    /// 渲染导航栏
    /// 创建包含所有页面导航按钮的水平布局
    fn view_navigation(&self) -> Element<Message> {
        row![
            // 任务列表导航按钮
            self.nav_button("任务列表", Page::TodoList),

            // 添加任务导航按钮
            self.nav_button("添加任务", Page::AddTodo),

            // 统计信息导航按钮
            self.nav_button("统计信息", Page::Statistics),
        ]
            .spacing(10)
            .into()
    }

    /// 创建导航按钮
    ///
    /// # 参数
    /// - `label`: 按钮显示文本
    /// - `page`: 按钮对应的目标页面
    ///
    /// # 返回值
    /// 配置好的导航按钮元素
    fn nav_button(&self, label: &str, page: Page) -> Element<Message> {
        // 检查按钮是否对应当前活动页面
        let is_active = self.current_page == page;

        // 创建按钮，根据是否活动状态应用不同样式
        button(text(label))
            .on_press(Message::NavigateTo(page))
            .style(if is_active {
                // 活动页面使用次要主题（通常更突出）
                secondary_theme()
            } else {
                // 非活动页面使用主要主题
                primary_theme()
            })
            .into()
    }

    /// 渲染内容区域
    /// 根据当前页面显示相应的子页面内容
    fn view_content(&self) -> Element<Message> {
        container(
            match self.current_page {
                // 显示添加任务页面，并将消息映射到主应用消息
                Page::AddTodo => self.add_todo_page.view().map(Message::AddTodo),

                // 显示任务列表页面，并将消息映射到主应用消息
                Page::TodoList => self.todo_list_page.view().map(Message::TodoList),

                // 显示统计信息页面，并将消息映射到主应用消息
                Page::Statistics => self.statistics_page.view().map(Message::Statistics),
            }
        )
            .width(Length::Fill)   // 宽度填满可用空间
            .height(Length::Fill)  // 高度填满可用空间
            .into()
    }
}