pub mod models;
pub mod core;
pub mod storage;
pub mod app;
mod fonts;

use iced::Application;
use app::TodoApp;

fn main() -> iced::Result {
    println!("项目结构创建成功！");
    println!("开始实现待办事项系统...");

    TodoApp::run(iced::Settings {
        window: iced::window::Settings {
            size: iced::Size::new(800.0, 600.0),
            min_size: Some(iced::Size::new(600.0, 400.0)),
            ..Default::default()
        },
        default_font: fonts::chinese_font(),  // 设置默认字体
        ..Default::default()
    })
}
