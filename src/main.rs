pub mod models;
pub mod core;
pub mod storage;
pub mod app;

use iced::{Application, Font, Settings};
use app::TodoApp;

fn main() -> iced::Result {
    println!("项目结构创建成功！");
    println!("开始实现待办事项系统...");

    TodoApp::run(Settings {
        default_font: Some(Font::with_name("Microsoft YaHei")),
        window: iced::window::Settings {
            size: iced::Size::new(1200.0, 800.0),
            min_size: Some(iced::Size::new(800.0, 600.0)),
            ..Default::default()
        },
        ..Default::default()
    })
}