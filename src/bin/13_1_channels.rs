/*
Instead of sharing memory between threads, we can send messages between them.
Imagine two threads:
- Thread A produces information.
- Thread B receives and processes it.
Instead of giving both threads access to the same vector through a Mutex, Thread A sends messages through a channel.
           CHANNEL
       ┌──────────────┐
       │              │
       ▼              ▼
   SENDER           RECEIVER
   Thread A         Thread B

   "Hello" ──────────► Receive "Hello"

   "Task 1 done" ────► Receive "Task 1 done"

   "Task 2 done" ────► Receive "Task 2 done"
   using use std::sync::mpsc; mpsc = Multiple Producer, Single Consumer.

*/

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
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
    /*
       who owns the task
       Stage	                                    Who owns the Task?
    Before send()	                                Worker thread
    After successful send(),before recv()	            Channel
    After successful recv()	                        Main thread
        */
    let (sender, receiver) = mpsc::channel::<Task>();

    let handle = thread::spawn(move || {
        let mut task = Task::new(1, "Process AI request".to_string(), TaskStatus::Pending);

        // TODO 1: Change status to Completed.
        task.status = TaskStatus::Completed;
        // TODO 2: Send task through sender.
        sender.send(task).unwrap();
    });

    let task = receiver.recv().unwrap();

    task.print();
    handle.join().unwrap();
}
