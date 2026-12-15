use crate::Task;
use crate::TaskStatus;
use crate::{Printable, Project};

#[test]
fn test_create_task() {
    let task = Task::new(1, "Learn Rust".to_string(), TaskStatus::Pending);

    assert_eq!(task.id, 1);
    assert_eq!(task.title, "Learn Rust");
    assert_eq!(task.status, TaskStatus::Pending);
}

#[test]
fn test_update_task() {
    let task = Task::new(1, "Learn Rust".to_string(), TaskStatus::Pending);

    let mut tasks: Vec<Task> = vec![task];

    let result = Task::update_status(1, &mut tasks, TaskStatus::InProgress);
    assert!(result.is_ok());
    assert_eq!(tasks[0].id, 1);
    assert_eq!(tasks[0].title, "Learn Rust");
    assert_eq!(tasks[0].status, TaskStatus::InProgress);
}

#[test]
fn test_update_invalid_task() {
    let mut tasks = vec![Task::new(1, "Learn Rust".to_string(), TaskStatus::Pending)];

    let result = Task::update_status(99, &mut tasks, TaskStatus::Completed);

    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Task not found");
    assert_eq!(tasks[0].status, TaskStatus::Pending);
}

#[test]
fn test_printable_trait() {
    let task = Task::new(1, "Learn Rust".to_string(), TaskStatus::Pending);
    let project = Project::new(1, "Rust programming Language".to_string());

    task.print();
    project.print();
}


