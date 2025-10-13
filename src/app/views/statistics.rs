use iced::{
    widget::{button, column, container, row, text},
    Alignment, Element, Length,
};

use crate::app::components::buttons::{secondary_theme, primary_theme};

/// 统计页面消息枚举
/// 定义统计页面中用户可执行的操作
#[derive(Debug, Clone)]
pub enum Message {
    /// 刷新统计数据 - 重新从数据源加载最新统计信息
    RefreshStats,

    /// 导出数据 - 将统计数据导出到外部文件
    ExportData,
}

/// 统计页面状态结构体
/// 管理统计页面的所有数据和状态
#[derive(Debug, Clone)]
pub struct StatisticsPage {
    /// 页面显示的统计数据
    pub stats: Stats,
}

/// 总体统计数据
/// 包含待办事项的总体统计信息
#[derive(Debug, Clone)]
pub struct Stats {
    /// 总任务数量
    pub total_todos: usize,

    /// 已完成任务数量
    pub completed_todos: usize,

    /// 进行中任务数量（未完成）
    pub active_todos: usize,

    /// 任务完成率（百分比）
    pub completion_rate: f64,

    /// 按优先级分类的统计信息
    pub priority_stats: PriorityStats,
}

/// 优先级统计数据
/// 按任务优先级分类的统计信息
#[derive(Debug, Clone)]
pub struct PriorityStats {
    /// 高优先级任务数量
    pub high: usize,

    /// 中优先级任务数量
    pub medium: usize,

    /// 低优先级任务数量
    pub low: usize,
}

impl StatisticsPage {
    /// 创建新的统计页面实例
    /// 初始化所有统计数据为零值
    pub fn new() -> Self {
        Self {
            stats: Stats {
                total_todos: 0,
                completed_todos: 0,
                active_todos: 0,
                completion_rate: 0.0,
                priority_stats: PriorityStats {
                    high: 0,
                    medium: 0,
                    low: 0,
                },
            },
        }
    }

    /// 处理统计页面消息
    /// 根据用户操作更新页面状态
    pub fn update(&mut self, message: Message) {
        match message {
            // 刷新统计数据
            Message::RefreshStats => {
                // TODO: 从controller重新加载统计数据
                // 实际开发中应调用数据层接口获取最新数据
                println!("刷新统计数据");
                self.calculate_sample_stats();
            }

            // 导出数据到文件
            Message::ExportData => {
                // TODO: 导出数据到文件
                // 实际开发中应实现数据导出功能（如CSV、JSON格式）
                println!("导出数据");
            }
        }
    }

    /// 渲染统计页面
    /// 构建完整的统计信息展示界面
    pub fn view(&self) -> Element<Message> {
        // 页面标题
        let header = container(
            text("统计信息")
                .size(24)  // 24像素字体大小，突出标题
        )
            .width(Length::Fill)   // 宽度填满容器
            .center_x();           // 水平居中

        // 操作按钮区域
        let action_buttons = row![
            // 刷新统计按钮 - 使用次要样式
            button("刷新统计")
                .on_press(Message::RefreshStats)  // 绑定刷新事件
                .style(secondary_theme()),

            // 导出数据按钮 - 使用主要样式，突出重要操作
            button("导出数据")
                .on_press(Message::ExportData)    // 绑定导出事件
                .style(primary_theme()),
        ]
            .spacing(10);  // 按钮间距10像素

        // 总体概览统计卡片
        let overview = self.view_overview();

        // 优先级分布统计
        let priority_stats = self.view_priority_stats();

        // 垂直排列所有页面组件
        column![
            header,          // 页面标题
            action_buttons,  // 操作按钮
            overview,        // 总体概览
            priority_stats,  // 优先级分布
        ]
            .spacing(20)  // 组件间距20像素
            .into()
    }

    /// 刷新页面数据
    /// 重新计算并更新统计信息
    pub fn refresh_data(&mut self) {
        // 重新计算统计数据
        // 实际开发中应从数据源获取最新数据
        self.calculate_sample_stats();
    }

    /// 渲染总体概览统计
    /// 显示任务总数、完成数、进行中数和完成率
    fn view_overview(&self) -> Element<Message> {
        let stats = &self.stats;

        // 创建统计卡片行
        let cards = row![
            // 总任务数卡片
            self.stat_card("总计", &stats.total_todos.to_string()),

            // 已完成任务数卡片
            self.stat_card("已完成", &stats.completed_todos.to_string()),

            // 进行中任务数卡片
            self.stat_card("进行中", &stats.active_todos.to_string()),

            // 完成率卡片（格式化百分比）
            self.stat_card("完成率", &format!("{:.1}%", stats.completion_rate)),
        ]
            .spacing(15);  // 卡片间距15像素

        // 将卡片行包装在容器中返回
        container(cards).into()
    }

    /// 渲染优先级分布统计
    /// 显示高、中、低优先级任务的分布情况
    fn view_priority_stats(&self) -> Element<Message> {
        let stats = &self.stats.priority_stats;

        container(
            column![
                // 分布标题
                text("优先级分布").size(18),  // 18像素字体大小

                // 优先级卡片行
                row![
                    // 高优先级任务数卡片
                    self.priority_card("高优先级", stats.high),

                    // 中优先级任务数卡片
                    self.priority_card("中优先级", stats.medium),

                    // 低优先级任务数卡片
                    self.priority_card("低优先级", stats.low),
                ]
                .spacing(15),  // 卡片间距15像素
            ]
                .spacing(15)  // 标题和卡片间距15像素
        )
            .into()
    }

    /// 创建统计卡片组件
    ///
    /// # 参数
    /// - `title`: 卡片标题（如"总计"、"已完成"等）
    /// - `value`: 卡片显示的值（如任务数量、百分比等）
    ///
    /// # 返回值
    /// 配置好的统计卡片元素
    fn stat_card(&self, title: &str, value: &str) -> Element<Message> {
        container(
            column![
                // 数值显示 - 使用较大字体突出显示
                text(value).size(20),  // 20像素字体大小

                // 标题显示 - 使用较小字体作为说明
                text(title).size(14),  // 14像素字体大小
            ]
                .spacing(10)  // 数值和标题间距10像素
                .align_items(Alignment::Center),  // 居中对齐
        )
            .padding(20)  // 内边距20像素，提供舒适的视觉空间
            .style(container_styles::card)  // 应用卡片样式
            .into()
    }

    /// 创建优先级统计卡片组件
    ///
    /// # 参数
    /// - `title`: 优先级标题（如"高优先级"）
    /// - `count`: 该优先级的任务数量
    ///
    /// # 返回值
    /// 配置好的优先级卡片元素
    fn priority_card(&self, title: &str, count: usize) -> Element<Message> {
        container(
            column![
                // 优先级标题
                text(title).size(16),  // 16像素字体大小

                // 任务数量 - 使用较大字体突出显示
                text(count.to_string()).size(24),  // 24像素字体大小
            ]
                .spacing(10)  // 标题和数量间距10像素
                .align_items(Alignment::Center),  // 居中对齐
        )
            .padding(20)  // 内边距20像素
            .style(container_styles::card)  // 应用卡片样式
            .into()
    }

    /// 计算示例统计数据
    /// 用于演示和测试的临时数据生成方法
    /// 实际开发中应替换为从数据层获取真实数据
    fn calculate_sample_stats(&mut self) {
        // 临时示例统计数据
        // 这些数据用于演示界面效果
        self.stats = Stats {
            total_todos: 15,        // 总任务数：15
            completed_todos: 8,     // 已完成：8
            active_todos: 7,        // 进行中：7
            completion_rate: 53.3,  // 完成率：53.3%
            priority_stats: PriorityStats {
                high: 3,    // 高优先级：3个任务
                medium: 8,  // 中优先级：8个任务
                low: 4,     // 低优先级：4个任务
            },
        };
    }
}

/// 容器样式模块
/// 定义统计页面中使用的容器样式
mod container_styles {
    use iced::{Background, Color, Theme};
    use iced::widget::container;

    /// 统计卡片样式
    /// 为统计信息提供统一的视觉外观
    pub fn card(theme: &Theme) -> container::Appearance {
        let palette = theme.extended_palette();

        container::Appearance {
            // 黑色背景，与深色主题协调
            background: Some(Background::Color(Color::from_rgb(0.0, 0.0, 0.0))),

            // 边框样式
            border: iced::Border {
                radius: 8.0.into(),    // 8像素圆角，提供卡片视觉效果
                width: 1.0,            // 1像素边框宽度
                color: palette.background.strong.color,  // 使用主题的强背景色作为边框
            },

            // 其他样式属性使用默认值
            ..Default::default()
        }
    }
}