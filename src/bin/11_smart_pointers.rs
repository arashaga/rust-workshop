/*
2. Why would you use Box<T>?
Reason 1: Trait objects
Vec<Box<dyn Printable>>
This allows you to store different concrete types behind a common trait interface.
Reason 2: Recursive data structures
Imagine a linked list containing tasks.
struct TaskNode {
    task: Task,
    next: Option<TaskNode>,
}
But this doesn't compile!Because Rust needs to know the size of a struct at compile time.
How much memory should Rust allocate for one TaskNode?
struct TaskNode {
    task: Task,
    next: Option<Box<TaskNode>>,
}
    Now Rust knows the size.Because Box<TaskNode> is a pointer-sized owner, regardless of how many nodes follow it.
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

fn main() {
    let task1 = Task::new(1, "Learn ownership".to_string(), TaskStatus::Completed);
    let task2 = Task::new(2, "Practice enums".to_string(), TaskStatus::Pending);

    let mut first = TaskNode::new(task1);
    let second = TaskNode::new(task2);

    first.next = Some(Box::new(second));

    first.task.print();
    /*
        to avoid taking the ownership by using just unwrap use this or as_ref
        if let Some(next_node) = &first.next {
        next_node.task.print();
    }
         */
    first.next.as_ref().unwrap().task.print();
}
