/*
You've already learned:
- Arc<T> allows multiple threads to share ownership.
- Mutex<T> protects data so only one thread can modify it at a time.
- move transfers captured values into a closure.
- thread::spawn() creates a new thread.
- .join() waits for a thread to finish.

The problem: Multiple threads modifying the same Task
The solution: Arc<Mutex<T>>
usize
  │
  ▼
Mutex<T>
  │
  │ Protects the counter
  ▼
Arc<Mutex<T>>
  │
  │ Allows multiple threads to own it
  ▼
Shared, synchronized counter
look at this snippet:
    for _ in 0..3 {
        let shared_counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            let mut value = shared_counter.lock().unwrap();

            *value += 1;
        });

pay attention to let mut value = shared_counter.lock().unwrap(); and *value += 1;
the type of the value is MutexGuard<'_, i32> which is a guard you dfrefrence the gudard
by using *value to access the integer inside the Mutex
for counter example
TIME ─────────────────────────────────────►

Worker 1:  [LOCK][READ][+1][WRITE][UNLOCK]

Worker 2:             [WAIT] [LOCK][+1][UNLOCK]

Worker 3:                  [WAIT] [WAIT][LOCK][+1][UNLOCK]
The order of execution is unpredictable, but all three increments are protected.

*/

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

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

fn complete_task(task: &Mutex<Task>) -> Result<(), String> {
    let mut locked_task = task
        .lock()
        .map_err(|_| "Failed to acquire lock".to_string());
    locked_task.unwrap().status = TaskStatus::Completed;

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

fn main() {
    let tasks = Arc::new(Mutex::new(vec![
        Task::new(1, "Learn Rust".to_string(), TaskStatus::Pending),
        Task::new(2, "Learn Arc".to_string(), TaskStatus::Pending),
        Task::new(3, "Learn Mutex".to_string(), TaskStatus::Pending),
    ]));
    let mut handles = Vec::new();

    for id in 1..=3 {
        // TODO 1: Clone the Arc handle.
        let shared_tasks = Arc::clone(&tasks);

        // TODO 2: Spawn a thread using move.
        let handle = thread::spawn(move || {
            let mut locked_tasks = shared_tasks.lock().unwrap();
            let task = locked_tasks.iter_mut().find(|task| task.id == id);
            task.unwrap().status = TaskStatus::Completed; // MutexGuard dropped; lock released.

            println!("Worker {id} finished");
        });

        // TODO 6: Store the JoinHandle.
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
    let locked_tasks = tasks.lock().unwrap();

    Task::print_tasks(&locked_tasks);
}
