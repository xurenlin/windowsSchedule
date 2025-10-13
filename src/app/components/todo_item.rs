use iced::widget::{checkbox, container, row, text};
use iced::{Alignment, Element, Length};

use crate::models::todo::Todo;

/// 渲染单个待办事项项的组件
///
/// 这个组件负责显示单个待办事项的完整信息，包括：
/// - 完成状态复选框
/// - 任务标题
/// - 任务描述（如果有）
/// - 优先级指示器
/// - 操作按钮（编辑、删除）
///
/// # 参数
/// - `todo`: 待办事项的引用，包含任务的所有信息
///
/// # 返回值
/// 渲染好的待办事项项元素
pub fn todo_item(todo: &Todo) -> Element<'static, ()> {
    // 根据任务完成状态显示不同的状态文本
    // 已完成任务显示"已完成"，未完成任务显示"进行中"
    let status_text = if todo.completed {
        "已完成"
    } else {
        "进行中"
    };

    // 根据任务优先级显示相应的优先级文本
    // 用于在界面上直观展示任务的重要程度
    let priority_text = match todo.priority {
        crate::models::todo::Priority::High => "高优先级",
        crate::models::todo::Priority::Medium => "中优先级",
        crate::models::todo::Priority::Low => "低优先级",
    };

    // 创建任务项的主要容器
    // 使用垂直布局来组织任务的不同信息层次
    container(
        // 垂直列布局，包含任务的主要信息和描述
        iced::widget::column![
            // 第一行：任务状态、标题、优先级和操作按钮
            row![
                // 完成状态复选框
                // 允许用户切换任务的完成状态
                checkbox("", todo.completed)
                    .size(18),  // 设置复选框大小为18像素

                // 任务标题
                // 使用较大的字体突出显示任务主要内容
                text(&todo.title)
                    .size(16)       // 16像素字体大小
                    .width(Length::Fill),  // 宽度填满可用空间

                // 优先级文本显示
                // 使用较小字体显示任务的优先级
                text(priority_text)
                    .size(12),  // 12像素字体大小

                // 状态文本显示
                // 明确指示任务的当前状态
                text(status_text)
                    .size(12),  // 12像素字体大小
            ]
            .spacing(10)  // 行内元素间距10像素
            .align_items(Alignment::Center),  // 垂直居中对齐

            // 任务描述区域（如果有描述内容）
            // 仅在任务有描述内容时显示
            if !todo.description.is_empty() {
                container(
                    text(&todo.description)
                        .size(14)  // 14像素字体大小，略小于标题
                )
                .padding([0, 0, 0, 30])  // 左侧30像素内边距，实现缩进效果
            } else {
                // 如果任务没有描述，返回空容器占位
                container(text(""))
            },
        ]
            .spacing(5)  // 列内元素间距5像素
    )
        .padding(15)  // 容器内边距15像素，提供舒适的视觉间距
        .style(container_styles::bordered_box)  // 应用带边框的容器样式
        .into()  // 转换为Element类型返回
}

/// 容器样式模块
/// 定义任务项的外观样式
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