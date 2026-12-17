/*
Understanding RefCell<T>
with Rc:: you could create a shared object that different vars
could use but if you want to modify the shared object you get an error. Because Rc<T> allows
multiple owners to read the same value, but it doesn't allow ordinary mutable access when the value is shared.
RefCell<T> allows you to modify a value through a shared reference by enforcing Rust's borrowing rules
at runtime rather than entirely at compile time.
use refCell::new and then var.borrow_mut().property = something_new;
RefCell allows interior mutability, meaning its contents can change even when
the RefCell itself is accessed through a shared reference.
 you can use it with
*/

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
}

impl Task {
    fn new(id: u32, title: String, status: TaskStatus) -> Self {
        Self { id, title, status }
    }

    fn print_tasks(tasks: &[Task]) {
        for t in tasks {
            println!("{}: {} - {:?}", t.id, t.title, t.status);
        }
    }

    fn update_status(id: u32, tasks: &mut [Task], status: TaskStatus) -> Result<(), String> {
        // remember iter_mut for mut , here we use find instead of fiolter because we just need to fine one instead
        // of a collection
        let task = tasks
            .iter_mut()
            .find(|task| task.id == id)
            .ok_or("Task not found".to_string())?; //expect("The id is not found"); //unwrap();

        task.status = status;

        Ok(()) // you need to do this since you used ok_or that changes opions to Result
    }
}
impl Printable for Task {
    fn print(&self) {
        //TaskStatus implements Debug so {:?}
        println!(
            "Task id: {}, Task title: {}, Status: {:?}",
            self.id, self.title, self.status
        );
    }
}

struct TaskView<'a> {
    task: &'a Task,
}

impl<'a> TaskView<'a> {
    fn new(task: &'a Task) -> Self {
        Self { task }
    }

    fn show(&self) {
        println!(
            "{}, {}, {:?}",
            self.task.id, self.task.title, self.task.status,
        );
    }
}

struct TaskNode {
    task: Task,
    next: Option<Box<TaskNode>>,
}

impl TaskNode {
    fn new(task: Task) -> Self {
        Self { task, next: None }
    }
}

#[derive(Debug)]
enum TaskAction {
    Create(String),
    Complete(u32),
    Delete(u32),
}

trait Printable {
    fn print(&self);
}

struct Project {
    id: u32,
    name: String,
}

impl Project {
    fn new(id: u32, name: String) -> Self {
        Self { id, name }
    }
}
impl Printable for Project {
    fn print(&self) {
        println!("Project id: {}, Project Name: {}", self.id, self.name);
    }
}

struct ProjectWithTask {
    id: u32,
    name: String,
    task: Rc<Task>,
}

impl ProjectWithTask {
    fn new(id: u32, name: String, task: Rc<Task>) -> Self {
        Self { id, name, task }
    }
}

struct SharedProject {
    id: u32,
    name: String,
    task: Rc<RefCell<Task>>,
}

impl SharedProject {
    fn new(id: u32, name: String, task: Rc<RefCell<Task>>) -> Self {
        Self { id, name, task }
    }
}
fn print_all<T: Printable>(items: &[T]) {
    for item in items {
        item.print();
    }
}

//Declares a lifetime parameter named 'a.Says the input slice is borrowed for lifetime 'a.
//Says that if the function returns a Task reference, the returned reference is tied to that same lifetime.
// basically The Task reference returned by this function cannot be used beyond the lifetime permitted by the borrowed tasks.
fn find_task<'a>(tasks: &'a [Task], id: u32) -> Option<&'a Task> {
    tasks.iter().find(|task| task.id == id)
}

fn filter_tasks<'a>(tasks: &'a [Task], status: TaskStatus) -> Vec<&'a Task> {
    tasks.iter().filter(|task| task.status == status).collect()
}

fn count_completed(tasks: &[Task]) -> usize {
    let mut count = 0;

    // TODO:
    tasks.iter().for_each(|task| {
        if task.status == TaskStatus::Completed {
            count += 1;
        }
    });

    count
}

fn complete_with_callback<F>(tasks: &mut [Task], id: u32, callback: F) -> Result<(), String>
where
    F: FnOnce(),
{
    Task::update_status(id, tasks, TaskStatus::Completed)?;
    callback();
    Ok(())
}

fn process_action(action: TaskAction, tasks: &mut Vec<Task>) -> Result<(), String> {
    match action {
        TaskAction::Create(title) if title.trim().is_empty() => {
            // match guard
            return Err("Task title cannot be empty".to_string());
        }
        TaskAction::Create(title) => {
            let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
            let task = Task::new(id, title, TaskStatus::Pending);

            tasks.push(task);
        }

        TaskAction::Complete(id) => {
            Task::update_status(id, tasks, TaskStatus::Completed)?;
        }

        TaskAction::Delete(id) => {
            if !tasks.iter().any(|task| task.id == id) {
                return Err("Task not found".to_string());
            }

            tasks.retain(|task| task.id != id);
        }
    }

    Ok(())
}
use std::thread;
fn main() {
    let task = Rc::new(RefCell::new(Task::new(
        1,
        "Learn ownership".to_string(),
        TaskStatus::Pending,
    )));

    let project1 = SharedProject::new(1, "Rust Framework".to_string(), Rc::clone(&task));

    let project2 = SharedProject::new(2, "AI Agent".to_string(), Rc::clone(&task));

    project1.task.borrow_mut().status = TaskStatus::Completed;

    println!("Project 2 task status: {:?}", project2.task.borrow().status);
}
