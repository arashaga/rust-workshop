/*
Arc stands for Atomically Reference Counted.
However, Rc<T> cannot safely be shared between threads because its reference counting isn't thread-safe.
That's where Arc<T> comes in.

Comparing Box, Rc, and Arc
Feature         	        Box<T>	                Rc<T>	                Arc<T>
Owns its value	              Yes	                 Yes	                Yes
Multiple owners	                No	                 Yes             	    Yes
Can share across threads	When T is thread-safe	 No	             When T is thread-safe
Reference counting	            No	                 Yes	             Yes, atomic
Automatically permits shared mutation No            	No                  	No
*/

use std::rc::Rc;
use std::sync::Arc;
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
    let task = Arc::new(Task::new(
        1,
        "Learn ownership".to_string(),
        TaskStatus::Pending,
    ));

    let mut handles = Vec::new();
    for i in 0..3 {
        // TODO 1: Clone the Arc handle.
        let task = Arc::clone(&task);

        // TODO 2: Spawn a thread using a move closure.
        // read the block after main to undersrtand some concepts
        let handle = thread::spawn(move || {
            println!("Thread number: {i}");
            task.print();
        });

        // TODO 3: Print the thread number and the task.

        // TODO 4: Store the JoinHandle in handles.
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final owners: {}", Arc::strong_count(&task));
}

/*
what does it mean that thread::spawn() requires a closure that can safely outlive the function that created it?
The key is understanding that a new thread can continue running even after the function that started it has finished.
use std::thread;
use std::time::Duration;

fn main() {
    thread::spawn(|| {
        thread::sleep(Duration::from_secs(3));
        println!("Worker finished!");
    });

    println!("Main finished!");
}
What happens?
The main thread starts a worker thread.
The worker sleeps for three seconds.
Meanwhile, the main thread prints: Main finished!
The program may terminate before the worker prints anything.
Why? Because Rust doesn't automatically wait for spawned threads.
Now imagine that instead of the main function, we have an ordinary function that starts a thread.
This is where the lifetime issue becomes clearer.

now consider this:
use std::thread;
use std::time::Duration;

fn start_worker() {
    let message = String::from("Hello from Rust!");

    thread::spawn(|| {
        thread::sleep(Duration::from_secs(3));
        println!("{message}");
    });
}

fn main() {
    start_worker();

    println!("Back in main");
}
    This code does not compile.
Step 1: start_worker() creates a String, The function owns the String.
Step 2: You start a thread,Without move, this closure would normally borrow message because it only needs to read it.
start_worker()
    │
    ├── message: String
    │
    └── Worker thread
            │
            └── &message
Step 3: start_worker() finishesHere's the problem.The worker might still be sleeping when start_worker() returns.
When the function finishes, its local message is dropped.But the worker still wants to use it!
TIME ────────────────────────────────────────►

start_worker()
    Create message
    Start worker
    Return
    Drop message
         │
         ▼
         X  String no longer exists

Worker thread
    Start
    Sleep 3 seconds
    Wake up
    Try to read message  ← DANGER!

Solution: Use move
use std::thread;
use std::time::Duration;

fn start_worker() -> thread::JoinHandle<()> {
    let message = String::from("Hello from Rust!");

    thread::spawn(move || {
        thread::sleep(Duration::from_secs(3));
        println!("{message}");
    })
}

fn main() {
    let handle = start_worker();

    println!("Back in main");

    handle.join().unwrap();
}
The move keyword tells Rust to capture message by value.
Since String isn't Copy, ownership moves into the closure.
*/
