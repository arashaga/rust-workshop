/*
Refresher:
enum Option<T> {
    Some(T),
    None,
}
 vs

 enum Result<T, E> {
    Ok(T),
    Err(E),
}

Option<T> means a value may or may not exist.
Result<T, E> means an operation may succeed or fail with an error.

tasks.iter_mut().find(|task| task.id == id) returns:
Option<&mut Task> So the result is either:Some(&mut Task) or None

Method	                 Input	       What it does on success	            What happens on failure
.unwrap()	        Option or Result	Extracts the value	                Panics
.expect("message")	Option or Result	Extracts the value	                Panics with your message
.ok()	               Result<T,E>	    Converts Ok(T) to Some(T)	        Converts Err(E) to None
.ok_or(error)	        Option<T>	    Converts Some(T) to Ok(T)	        Converts None to Err(error)
?	                 Option or Result	Extracts the value and continues	Returns early with None or an error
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

fn process_action(action: TaskAction, tasks: &mut Vec<Task>) -> Result<(), String> {
    match action {
        TaskAction::Create(title) => {
            if title.trim().is_empty() {
                // match guard
                return Err("Task title cannot be empty".to_string());
            }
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
/*
There are two references involved: the borrowed slice going in and the borrowed Task coming out.
Rust needs to ensure that the returned reference cannot outlive the tasks it refers to.
For this particular function, Rust can infer that relationship automatically using lifetime elision.
You could write the same signature explicitly:
Here, 'a describes the relationship between the input borrow and the returned reference.
It doesn't extend how long the original tasks live.
dangling reference exmaple
fn main() {
    let reference;

    {
        let name = String::from("Rust");
        reference = &name;
    }

    println!("{}", reference); // ERROR
}

*/
fn main() {
    let mut tasks = vec![
        Task::new(1, "Learn ownership".to_string(), TaskStatus::Pending),
        Task::new(2, "Practice enums".to_string(), TaskStatus::Pending),
    ];

    process_action(TaskAction::Complete(1), &mut tasks).unwrap();

    tasks[0].print();

    //unwrap panics on failure
    process_action(TaskAction::Create("".to_string()), &mut tasks)
        .unwrap_or_else(|error| println!("Error: {error}"));

    /*
        or
        if let Err(error) =
        process_action(TaskAction::Create("".to_string()), &mut tasks)
    {
        println!("Error: {error}");
    }

    or
    process_action(TaskAction::Create("".to_string()), &mut tasks)
    .inspect_err(|error| println!("Error: {error}"));
         */

    //tasks[2].print();
}
