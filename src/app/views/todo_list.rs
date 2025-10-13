use iced::{
    widget::{button, checkbox, column, container, row, scrollable, Column, text, text_input},
    Alignment, Element, Length,
};
use crate::app::components::buttons::{secondary_theme, primary_theme, danger_theme};
pub use crate::models::todo::{Todo, Priority};

/// 任务列表页面消息枚举
/// 定义用户在任务列表页面可以执行的所有操作
#[derive(Debug, Clone)]
pub enum Message {
    /// 搜索框内容变化 - 用户输入搜索关键词
    SearchChanged(String),

    /// 过滤器变化 - 用户切换任务筛选条件
    FilterChanged(Filter),

    /// 切换任务完成状态 - 用户勾选或取消勾选任务
    ToggleTodo(u32),

    /// 删除任务 - 用户删除指定任务
    DeleteTodo(u32),

    /// 编辑任务 - 用户请求编辑任务内容
    EditTodo(u32),

    /// 刷新数据 - 用户手动刷新任务列表
    Refresh,
}

/// 任务过滤器枚举
/// 定义任务列表的筛选条件
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    /// 显示所有任务（无筛选）
    All,

    /// 仅显示未完成的任务
    Active,

    /// 仅显示已完成的任务
    Completed,
}

/// 任务列表页面状态结构体
/// 管理任务列表页面的所有数据和状态
#[derive(Debug, Clone)]
pub struct TodoListPage {
    /// 任务列表数据
    pub todos: Vec<Todo>,

    /// 搜索框中的文本内容
    pub search_text: String,

    /// 当前应用的过滤器类型
    pub current_filter: Filter,
}

impl TodoListPage {
    /// 创建新的任务列表页面实例
    /// 初始化空的任务列表和默认状态
    pub fn new() -> Self {
        // TODO: 从controller加载初始数据
        // 实际开发中应调用数据层接口获取任务列表
        Self {
            todos: vec![],           // 空任务列表
            search_text: String::new(),  // 空搜索文本
            current_filter: Filter::All, // 默认显示所有任务
        }
    }

    /// 处理任务列表页面消息
    /// 根据用户操作更新页面状态
    pub fn update(&mut self, message: Message) {
        match message {
            // 搜索框内容变化
            Message::SearchChanged(text) => {
                self.search_text = text;
                // 搜索文本变化会自动触发列表重新渲染
            }

            // 过滤器变化
            Message::FilterChanged(filter) => {
                self.current_filter = filter;
                // 过滤器变化会自动触发列表重新渲染
            }

            // 切换任务完成状态
            Message::ToggleTodo(id) => {
                // 查找指定ID的任务
                if let Some(todo) = self.todos.iter_mut().find(|t| t.id == id) {
                    // 切换完成状态
                    todo.completed = !todo.completed;
                    // TODO: 调用controller更新状态到数据层
                    // 实际开发中应调用数据层接口保存状态变更
                }
            }

            // 删除任务
            Message::DeleteTodo(id) => {
                // 从任务列表中移除指定ID的任务
                self.todos.retain(|todo| todo.id != id);
                // TODO: 调用controller删除任务到数据层
                // 实际开发中应调用数据层接口删除任务
            }

            // 编辑任务
            Message::EditTodo(id) => {
                // TODO: 跳转到编辑页面或打开编辑对话框
                // 实际开发中应实现任务编辑功能
                println!("编辑任务: {}", id);
            }

            // 刷新数据
            Message::Refresh => {
                // TODO: 从controller重新加载数据
                // 实际开发中应调用数据层接口获取最新数据
                println!("刷新数据");
                self.load_sample_data(); // 临时使用示例数据
            }
        }
    }

    /// 渲染任务列表页面
    /// 构建完整的任务列表界面
    pub fn view(&self) -> Element<Message> {
        // 页面标题
        let header = container(
            text("任务列表")
                .size(24)  // 24像素字体大小，突出页面标题
        )
            .width(Length::Fill)   // 宽度填满容器
            .center_x();           // 水平居中

        // 控制栏（搜索、过滤、刷新）
        let controls = self.view_controls();

        // 任务列表内容
        let todo_list = self.view_todo_list();

        // 垂直排列所有页面组件
        column![
            header,      // 页面标题
            controls,    // 控制栏
            todo_list,   // 任务列表
        ]
            .spacing(20)  // 组件间距20像素
            .into()
    }

    /// 刷新页面数据
    /// 重新加载任务列表数据
    pub fn refresh_data(&mut self) {
        // TODO: 从controller重新加载数据
        // 实际开发中应调用数据层接口获取最新数据
        self.load_sample_data(); // 临时使用示例数据
    }

    /// 渲染控制栏
    /// 包含搜索框、过滤器按钮和刷新按钮
    fn view_controls(&self) -> Element<Message> {
        // 搜索输入框
        let search_input = text_input("搜索任务...", &self.search_text)
            .on_input(Message::SearchChanged)  // 绑定输入变化事件
            .padding(10)  // 内边距10像素
            .size(14)     // 14像素字体大小
            .width(Length::FillPortion(2));  // 占用2/3的可用宽度

        // 过滤器按钮组
        let filter_buttons = row![
            self.filter_button("全部", Filter::All),
            self.filter_button("进行中", Filter::Active),
            self.filter_button("已完成", Filter::Completed),
        ]
            .spacing(5);  // 按钮间距5像素

        // 刷新按钮
        let refresh_button = button("刷新")
            .on_press(Message::Refresh)  // 绑定刷新事件
            .style(secondary_theme());   // 使用次要样式

        // 水平排列所有控制元素
        row![
            search_input,    // 搜索框
            filter_buttons,  // 过滤器按钮
            refresh_button,  // 刷新按钮
        ]
            .spacing(15)  // 元素间距15像素
            .align_items(Alignment::Center)  // 垂直居中对齐
            .into()
    }

    /// 渲染任务列表
    /// 显示筛选后的任务列表，支持滚动
    fn view_todo_list(&self) -> Element<Message> {
        // 获取筛选后的任务列表
        let filtered_todos = self.get_filtered_todos();

        // 如果没有找到任务，显示空状态
        if filtered_todos.is_empty() {
            return container(
                column![
                    // 空状态提示文本
                    text("没有找到任务！").size(20),

                    // 刷新按钮
                    button("点击刷新")
                        .on_press(Message::Refresh)
                        .style(secondary_theme()),
                ]
                    .spacing(10)  // 文本和按钮间距10像素
                    .align_items(Alignment::Center),  // 居中对齐
            )
                .width(Length::Fill)   // 宽度填满
                .height(Length::Fixed(200.0))  // 固定高度200像素
                .center_x()  // 水平居中
                .center_y()  // 垂直居中
                .into();
        }

        // 创建可滚动的任务列表
        scrollable(
            // 使用Column组件包装所有任务项
            Column::with_children(
                // 将每个任务转换为界面元素
                filtered_todos
                    .iter()
                    .map(|todo| self.view_todo_item(todo))
                    .collect::<Vec<Element<Message>>>(),
            )
                .spacing(10),  // 任务项间距10像素
        )
            .height(Length::Fill)  // 高度填满可用空间
            .into()
    }

    /// 渲染单个任务项
    /// 显示任务的完整信息和操作按钮
    fn view_todo_item(&self, todo: &Todo) -> Element<Message> {
        // 将优先级枚举转换为可读文本
        let priority_text = match todo.priority {
            Priority::High => "高",
            Priority::Medium => "中",
            Priority::Low => "低",
        };

        // 复制任务ID到局部变量（用于闭包捕获）
        let todo_id = todo.id;

        // 任务项容器
        container(
            column![
                // 第一行：任务状态、标题、优先级和操作按钮
                row![
                    // 完成状态复选框
                    checkbox("", todo.completed)
                        .on_toggle(move |_| Message::ToggleTodo(todo_id))  // 使用复制的ID
                        .size(18),  // 18像素复选框大小

                    // 任务标题
                    text(&todo.title)
                        .size(16)       // 16像素字体大小
                        .width(Length::Fill),  // 宽度填满剩余空间

                    // 优先级文本
                    text(priority_text),

                    // 编辑按钮
                    button("编辑").on_press(Message::EditTodo(todo_id)),  // 使用复制的ID

                    // 删除按钮（使用危险样式）
                    button("删除")
                        .on_press(Message::DeleteTodo(todo_id))  // 使用复制的ID
                        .style(danger_theme()),
                ]
                .spacing(10)  // 行内元素间距10像素
                .align_items(Alignment::Center),  // 垂直居中对齐

                // 任务描述区域（如果有描述内容）
                if !todo.description.is_empty() {
                    container(
                        text(&todo.description)
                            .size(14)  // 14像素字体大小
                    )
                    .padding([0, 0, 0, 30])  // 左侧30像素内边距，实现缩进效果
                } else {
                    // 如果任务没有描述，返回空容器占位
                    container(text(""))
                },
            ]
                .spacing(5)  // 行和描述间距5像素
        )
            .style(container_styles::bordered_box)  // 应用带边框的容器样式
            .padding(15)  // 容器内边距15像素
            .into()
    }

    /// 创建过滤器按钮
    ///
    /// # 参数
    /// - `label`: 按钮显示文本
    /// - `filter`: 按钮对应的过滤器类型
    ///
    /// # 返回值
    /// 配置好的过滤器按钮元素
    fn filter_button(&self, label: &str, filter: Filter) -> Element<Message> {
        // 检查该过滤器是否被选中
        let is_selected = self.current_filter == filter;

        button(text(label))
            .on_press(Message::FilterChanged(filter))  // 绑定过滤器切换事件
            .padding(8)  // 按钮内边距8像素
            // 根据选中状态应用不同样式
            .style(if is_selected {
                primary_theme()    // 选中状态使用主要样式
            } else {
                secondary_theme()  // 未选中状态使用次要样式
            })
            .into()
    }

    /// 获取筛选后的任务列表
    /// 根据当前过滤器和搜索文本筛选任务
    ///
    /// # 返回值
    /// 经过筛选的任务引用列表
    fn get_filtered_todos(&self) -> Vec<&Todo> {
        // 首先根据当前过滤器筛选任务
        let filtered = match self.current_filter {
            Filter::All => self.todos.iter().collect(),  // 所有任务
            Filter::Active => self.todos.iter().filter(|todo| !todo.completed).collect(),  // 未完成
            Filter::Completed => self.todos.iter().filter(|todo| todo.completed).collect(),  // 已完成
        };

        // 如果搜索文本为空，直接返回过滤器结果
        if self.search_text.is_empty() {
            filtered
        } else {
            // 否则，在过滤器结果基础上进行搜索
            filtered
                .into_iter()
                .filter(|todo| {
                    // 搜索任务标题（不区分大小写）
                    todo.title.to_lowercase().contains(&self.search_text.to_lowercase()) ||
                        // 搜索任务描述（不区分大小写）
                        todo.description.to_lowercase().contains(&self.search_text.to_lowercase())
                })
                .collect()
        }
    }

    /// 加载示例数据
    /// 用于演示和测试的临时数据生成方法
    /// 实际开发中应替换为从数据层获取真实数据
    fn load_sample_data(&mut self) {
        // 临时示例数据
        // 这些数据用于演示界面效果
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

/// 容器样式模块
/// 定义任务列表页面中使用的容器样式
mod container_styles {
    use iced::{Background, Color, Theme};
    use iced::widget::container;

    /// 带边框的盒子样式
    /// 为任务项提供卡片式的视觉效果
    pub fn bordered_box(theme: &Theme) -> container::Appearance {
        let palette = theme.extended_palette();

        container::Appearance {
            // 黑色背景，与深色主题协调
            background: Some(Background::Color(Color::from_rgb(0.0, 0.0, 0.0))),

            // 边框样式定义
            border: iced::Border {
                radius: 8.0.into(),    // 8像素圆角，提供柔和的视觉效果
                width: 1.0,            // 1像素边框宽度
                color: palette.background.strong.color,  // 使用主题的强背景色作为边框颜色
            },

            // 其他样式属性使用默认值
            ..Default::default()
        }
    }
}