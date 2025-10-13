use iced::{
    widget::{button, column, container, row, text, text_input},
    Alignment, Element, Length,
};

use crate::app::components::buttons::{secondary_theme, primary_theme};

/// 添加任务页面的消息枚举
/// 定义页面中所有可能的用户交互事件
#[derive(Debug, Clone)]
pub enum Message {
    /// 任务标题输入框内容变化
    TitleChanged(String),

    /// 任务描述输入框内容变化
    DescriptionChanged(String),

    /// 优先级选择变化
    PriorityChanged(Priority),

    /// 提交添加任务表单
    AddTodo,

    /// 清空表单内容
    ClearForm,
}

/// 任务优先级枚举
/// 定义任务的三个优先级级别
#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    /// 低优先级 - 不紧急的任务
    Low,

    /// 中优先级 - 普通重要的任务
    Medium,

    /// 高优先级 - 紧急重要的任务
    High,
}

/// 添加任务页面状态结构体
/// 管理添加任务表单的所有状态信息
#[derive(Debug, Clone)]
pub struct AddTodoPage {
    /// 任务标题输入内容
    pub title: String,

    /// 任务描述输入内容
    pub description: String,

    /// 当前选中的优先级
    pub selected_priority: Priority,

    /// 最后添加的任务ID（用于显示成功消息）
    pub last_added_id: Option<u32>,

    /// 错误消息（用于显示验证错误）
    pub error_message: Option<String>,
}

impl AddTodoPage {
    /// 创建新的添加任务页面实例
    /// 初始化所有表单字段为默认值
    pub fn new() -> Self {
        Self {
            title: String::new(),
            description: String::new(),
            selected_priority: Priority::Medium,  // 默认选中中优先级
            last_added_id: None,
            error_message: None,
        }
    }

    /// 处理页面消息更新
    /// 根据消息类型更新页面状态
    pub fn update(&mut self, message: Message) {
        match message {
            // 标题输入框内容变化
            Message::TitleChanged(title) => {
                self.title = title;
                // 清除之前的错误消息
                self.error_message = None;
            }

            // 描述输入框内容变化
            Message::DescriptionChanged(description) => {
                self.description = description;
            }

            // 优先级选择变化
            Message::PriorityChanged(priority) => {
                self.selected_priority = priority;
            }

            // 提交添加任务
            Message::AddTodo => {
                // 验证标题不能为空
                if self.title.trim().is_empty() {
                    self.error_message = Some("任务标题不能为空".to_string());
                    return;
                }

                // TODO: 调用controller接口添加任务到数据层
                println!("添加任务: {}, 优先级: {:?}", self.title, self.selected_priority);

                // 模拟添加成功（实际开发中应从controller获取真实ID）
                self.last_added_id = Some(1);

                // 清空表单并重置状态
                self.clear_form();
                self.error_message = None;
            }

            // 清空表单
            Message::ClearForm => {
                self.clear_form();
                self.error_message = None;
            }
        }
    }

    /// 渲染添加任务页面
    /// 构建完整的页面布局和用户界面
    pub fn view(&self) -> Element<Message> {
        // 页面标题
        let header = container(
            text("添加新任务")
                .size(24)
        )
            .width(Length::Fill)
            .center_x();

        // 表单输入区域
        let form = self.view_form();

        // 操作按钮区域（包含状态消息）
        let actions = self.view_actions();

        // 垂直排列所有页面组件
        column![
            header,
            form,
            actions,
        ]
            .spacing(20)
            .align_items(Alignment::Center)
            .into()
    }

    /// 渲染表单输入区域
    /// 包含标题输入、描述输入和优先级选择
    fn view_form(&self) -> Element<Message> {
        // 标题输入框
        let title_input = column![
            text("任务标题").size(16),  // 输入框标签
            text_input("输入任务标题...", &self.title)
                .on_input(Message::TitleChanged)  // 绑定输入事件
                .padding(10)
                .size(16),
        ]
            .spacing(5)
            .width(Length::Fixed(400.0));  // 固定宽度保持布局一致

        // 描述输入框
        let description_input = column![
            text("任务描述").size(16),  // 输入框标签
            text_input("输入任务描述（可选）...", &self.description)
                .on_input(Message::DescriptionChanged)  // 绑定输入事件
                .padding(10)
                .size(16),
        ]
            .spacing(5)
            .width(Length::Fixed(400.0));  // 固定宽度保持布局一致

        // 优先级选择器
        let priority_selector = self.view_priority_selector();

        // 垂直排列所有表单字段
        column![
            title_input,
            description_input,
            priority_selector,
        ]
            .spacing(15)  // 字段间距
            .into()
    }

    /// 渲染优先级选择器
    /// 提供低、中、高三个优先级选项
    fn view_priority_selector(&self) -> Element<Message> {
        row![
            text("优先级:").size(16),  // 选择器标签
            self.priority_button("低", Priority::Low),
            self.priority_button("中", Priority::Medium),
            self.priority_button("高", Priority::High),
        ]
            .spacing(10)
            .align_items(Alignment::Center)
            .into()
    }

    /// 渲染操作区域
    /// 显示状态消息和操作按钮
    fn view_actions(&self) -> Element<Message> {
        // 如果有错误消息，显示错误状态
        if let Some(error) = &self.error_message {
            return container(
                column![
                    // 错误消息容器
                    container(
                        text(error)
                            .size(14)
                    )
                    .style(container_styles::error),  // 应用错误样式

                    // 操作按钮
                    self.action_buttons(),
                ]
                    .spacing(10)
            )
                .into();
        }

        // 如果添加成功，显示成功状态
        if let Some(id) = self.last_added_id {
            return container(
                column![
                    // 成功消息容器
                    container(
                        text(format!("任务添加成功! ID: {}", id))
                            .size(14)
                    )
                    .style(container_styles::success),  // 应用成功样式

                    // 操作按钮
                    self.action_buttons(),
                ]
                    .spacing(10)
            )
                .into();
        }

        // 默认状态：只显示操作按钮
        self.action_buttons()
    }

    /// 渲染操作按钮
    /// 包含清空表单和添加任务按钮
    fn action_buttons(&self) -> Element<Message> {
        row![
            // 清空表单按钮
            button(
                text("清空")
            )
            .on_press(Message::ClearForm)  // 绑定清空事件
            .padding(10)
            .style(secondary_theme()),  // 使用次要样式

            // 添加任务按钮
            button(
                text("添加任务")
            )
            .on_press(Message::AddTodo)  // 绑定添加事件
            .padding(10)
            // 根据标题是否为空动态改变按钮样式
            .style(if self.title.trim().is_empty() {
                secondary_theme()  // 标题为空时使用次要样式
            } else {
                primary_theme()    // 标题不为空时使用主要样式
            }),
        ]
            .spacing(10)
            .into()
    }

    /// 创建优先级选择按钮
    ///
    /// # 参数
    /// - `label`: 按钮显示文本
    /// - `priority`: 按钮对应的优先级
    ///
    /// # 返回值
    /// 配置好的优先级按钮元素
    fn priority_button(&self, label: &str, priority: Priority) -> Element<Message> {
        // 检查该优先级是否被选中
        let is_selected = self.selected_priority == priority;

        button(text(label))
            .on_press(Message::PriorityChanged(priority))  // 绑定优先级选择事件
            .padding(8)
            // 根据选中状态应用不同样式
            .style(if is_selected {
                primary_theme()    // 选中状态使用主要样式
            } else {
                secondary_theme()  // 未选中状态使用次要样式
            })
            .into()
    }

    /// 清空表单内容
    /// 重置所有输入字段为默认值
    fn clear_form(&mut self) {
        self.title.clear();
        self.description.clear();
        self.selected_priority = Priority::Medium;  // 重置为默认优先级
    }
}

/// 容器样式模块
/// 定义页面中使用的各种容器样式
mod container_styles {
    use iced::{Background, Color, Theme};
    use iced::widget::container;

    /// 错误消息容器样式
    /// 使用红色系颜色表示错误状态
    pub fn error(_theme: &Theme) -> container::Appearance {
        container::Appearance {
            // 浅红色背景 (RGB: 255, 204, 204)
            background: Some(Background::Color(Color::from_rgb(1.0, 0.8, 0.8))),

            // 红色边框
            border: iced::Border {
                radius: 8.0.into(),    // 8像素圆角
                width: 1.0,            // 1像素边框宽度
                color: Color::from_rgb(1.0, 0.3, 0.3),  // 深红色边框
            },

            ..Default::default()
        }
    }

    /// 成功消息容器样式
    /// 使用绿色系颜色表示成功状态
    pub fn success(_theme: &Theme) -> container::Appearance {
        container::Appearance {
            // 浅绿色背景 (RGB: 204, 255, 204)
            background: Some(Background::Color(Color::from_rgb(0.8, 1.0, 0.8))),

            // 绿色边框
            border: iced::Border {
                radius: 8.0.into(),    // 8像素圆角
                width: 1.0,            // 1像素边框宽度
                color: Color::from_rgb(0.3, 1.0, 0.3),  // 深绿色边框
            },

            ..Default::default()
        }
    }
}