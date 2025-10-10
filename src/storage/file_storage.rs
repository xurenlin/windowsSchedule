use crate::models::todo::Todo;

// TODO: 实现保存任务到文件接口
pub fn save_todos(todos: &[Todo]) -> Result<(), String> {
    // 你的实现代码
    println!("保存任务到文件");
    Ok(())
}

// TODO: 实现从文件加载任务接口
pub fn load_todos() -> Result<Vec<Todo>, String> {
    // 你的实现代码
    println!("从文件加载任务");
    Ok(Vec::new())
}