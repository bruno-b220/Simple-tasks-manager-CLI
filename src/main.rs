mod task;
mod todo;

use std::io::Error;

use todo::lib::Todo;
use task::lib::Task;

fn main() -> Result<(), Error> {
    let mut app = Todo::new()?;
    let args: Vec<String> = std::env::args().collect();

    // todo add arguments count check.
    // add better error messages
    // more commands.

    match args[1].as_str() {
        "add" => {
            // add custom flags
            for arg in args[2..].iter()  {
                let task = Task::new(0, arg, false);
                app.add(task)?;
            }
        }
        "ls" => {
            // add custom flags
            if !app.list() {
                eprintln!("Failed to list tasks.");
            }
        }
        _ => todo!("err msg")
    }

    Ok(())
}
