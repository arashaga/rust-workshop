// The Borrow Checker and Mutable References
/*
Imagine you want to find a task, update its status, and then add another task to the vector.

fn main() {
    let mut tasks = vec![
        Task::new(1, "Learn Rust".to_string(), TaskStatus::Pending),
        Task::new(2, "Learn Traits".to_string(), TaskStatus::Pending),
    ];

    let task = tasks.iter_mut().find(|task| task.id == 1).unwrap();

    task.status = TaskStatus::Completed;

    tasks.push(
        Task::new(3, "Learn Ownership".to_string(), TaskStatus::Pending)
    );

    println!("{}", task.title);
}
This code will not compile. Why? Because you're trying to modify the vector while still holding a
 mutable reference to one of its elements.when you call .iter_mut() The type of task is:&mut Task
 If Rust allowed you to keep using the old reference, you could access invalid memory.
 That's why the borrow checker rejects this code.
 if you call println!("{}", task.title); after the task.status Rust can determine that the mutable borrow ends at its last use.
 This is called non-lexical lifetimes (NLL).
*/
/*
Rust closures can capture values in three ways:

Capture behavior	            Relevant closure trait      	        Meaning
Shared borrowing	                 Fn	                 Can be called repeatedly without changing captured state
Mutable borrowing	                FnMut	             Can modify captured state
Taking ownership and consuming a capture FnOnce             May only be callable once
every Fn closure also implements FnMut and FnOnce, and every FnMut closure also implements FnOnce.
*/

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
/*
without 'a This will not compile.
Because you're defining a new type that stores a reference,
 and Rust needs its type definition to express how long that borrowed reference can remain valid.
 more interesting example:
 fn choose_task<'a>(
    task1: &'a Task,
    task2: &'a Task,
) -> &'a Task {
    if task1.title.len() > task2.title.len() {
        task1
    } else {
        task2
    }
}

without 'a it will not complie

*/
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

fn complete_and_add_followup(
    tasks: &mut Vec<Task>,
    id: u32,
    followup_title: String,
) -> Result<(), String> {
    let task = tasks
        .iter_mut()
        .find(|task| task.id == id)
        .ok_or("Task not found".to_string())?;
    task.status = TaskStatus::Completed;
    let new_id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
    let new_task = Task::new(new_id, followup_title, TaskStatus::Pending);
    // this will break your code due to borrow checker
    //println!("{}", task.title);
    tasks.push(new_task);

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
    let mut tasks = vec![
        Task::new(1, "Learn ownership".to_string(), TaskStatus::Completed),
        Task::new(2, "Practice enums".to_string(), TaskStatus::Pending),
        Task::new(3, "Practice Closures".to_string(), TaskStatus::Completed),
        Task::new(4, "Practice Match Guards".to_string(), TaskStatus::Pending),
    ];

    complete_and_add_followup(&mut tasks, 2, "borrow checker".to_string()).unwrap();

    for task in tasks {
        task.print();
    }
}
