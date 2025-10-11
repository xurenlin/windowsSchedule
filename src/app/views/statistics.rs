use iced::{
    widget::{button, column, container, row, text},
    Alignment, Element, Length,
};

use crate::app::components::buttons::{secondary_theme, primary_theme};


#[derive(Debug, Clone)]
pub enum Message {
    RefreshStats,
    ExportData,
}

#[derive(Debug, Clone)]
pub struct StatisticsPage {
    pub stats: Stats,
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub total_todos: usize,
    pub completed_todos: usize,
    pub active_todos: usize,
    pub completion_rate: f64,
    pub priority_stats: PriorityStats,
}

#[derive(Debug, Clone)]
pub struct PriorityStats {
    pub high: usize,
    pub medium: usize,
    pub low: usize,
}

impl StatisticsPage {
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

    pub fn update(&mut self, message: Message) {
        match message {
            Message::RefreshStats => {
                // TODO: 从controller重新加载统计数据
                println!("刷新统计数据");
                self.calculate_sample_stats();
            }
            Message::ExportData => {
                // TODO: 导出数据到文件
                println!("导出数据");
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let header = container(
            text("📊 统计信息")
                .size(24)
        )
            .width(Length::Fill)
            .center_x();

        let action_buttons = row![
            button("🔄 刷新统计")
                .on_press(Message::RefreshStats)
                .style(secondary_theme()),
            button("📤 导出数据")
                .on_press(Message::ExportData)
                .style(primary_theme()),
        ]
            .spacing(10);

        let overview = self.view_overview();
        let priority_stats = self.view_priority_stats();

        column![
            header,
            action_buttons,
            overview,
            priority_stats,
        ]
            .spacing(20)
            .into()
    }

    pub fn refresh_data(&mut self) {
        self.calculate_sample_stats();
    }

    fn view_overview(&self) -> Element<Message> {
        let stats = &self.stats;

        let cards = row![
            self.stat_card("总计", &stats.total_todos.to_string(), "📋"),
            self.stat_card("已完成", &stats.completed_todos.to_string(), "✅"),
            self.stat_card("进行中", &stats.active_todos.to_string(), "⏳"),
            self.stat_card("完成率", &format!("{:.1}%", stats.completion_rate), "📈"),
        ]
            .spacing(15);

        container(cards).into()
    }

    fn view_priority_stats(&self) -> Element<Message> {
        let stats = &self.stats.priority_stats;

        container(
            column![
                text("优先级分布").size(18),
                row![
                    self.priority_card("🔥 高优先级", stats.high),
                    self.priority_card("⭐ 中优先级", stats.medium),
                    self.priority_card("📝 低优先级", stats.low),
                ]
                .spacing(15),
            ]
                .spacing(15)
        )
            .into()
    }

    fn stat_card(&self, title: &str, value: &str, emoji: &str) -> Element<Message> {
        container(
            column![
                text(emoji).size(24),
                text(value).size(20),
                text(title).size(14),
            ]
                .spacing(5)
                .align_items(Alignment::Center),
        )
            .padding(20)
            .style(container_styles::card)
            .into()
    }

    fn priority_card(&self, title: &str, count: usize) -> Element<Message> {
        container(
            column![
                text(title).size(16),
                text(count.to_string()).size(24),
            ]
                .spacing(10)
                .align_items(Alignment::Center),
        )
            .padding(20)
            .style(container_styles::card)
            .into()
    }

    fn calculate_sample_stats(&mut self) {
        // 临时示例统计数据
        self.stats = Stats {
            total_todos: 15,
            completed_todos: 8,
            active_todos: 7,
            completion_rate: 53.3,
            priority_stats: PriorityStats {
                high: 3,
                medium: 8,
                low: 4,
            },
        };
    }
}

mod container_styles {
    use iced::{Background, Color, Theme};
    use iced::widget::container;

    pub fn card(theme: &Theme) -> container::Appearance {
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