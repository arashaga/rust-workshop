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

fn main() {
    // Trait objects let us store different concrete types
    // in one vector through a common trait interface.
    //
    // Dynamic dispatch selects the correct print() method at runtime.
    let items: Vec<Box<dyn Printable>> = vec![
        Box::new(Task::new(
            1,
            "Learn ownership".to_string(),
            TaskStatus::Completed,
        )),
        Box::new(Task::new(
            2,
            "Practice enums".to_string(),
            TaskStatus::Pending,
        )),
        Box::new(Project::new(1, "Rust Framework".to_string())),
        Box::new(Project::new(2, "AI Agent".to_string())),
    ];

    //println!("{tasks:#?}")

    // let completed: Vec<&Task> = tasks
    // .iter()
    // .filter(|task| task.status == TaskStatus::Completed)
    // .collect();

    //Task::print_tasks(&tasks);

    // match Task::update_status(2, &mut tasks, TaskStatus::InProgress) {
    //     Ok(()) => println!("Task updated successfully"),
    //     Err(error) => println!("Error: {error}"),
    // }
    // Task::print_tasks(&tasks);
    // tasks[0].print();

    // print_all(&projects);

    // try to borrow items instead of consuming it get used to it
    for item in &items {
        item.print();
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
