pub mod lib {
    use crate::task::lib::Task;

    use std::fs::*;
    use std::collections::HashMap;
    use std::io::BufRead;
    use std::io::Error;
    use std::io::BufReader;
    use std::io::{BufWriter, Write};

    static FILE_PATH: &str = "storage/tasks.txt";

    pub struct Todo {
        pub tasks: HashMap<u32, Task>
    }

    impl Todo {

        // initalize the object Todo
        pub fn new() -> Result<Self, Error> {
            let load = Todo::load_tasks()?;
            Ok(Self { tasks: HashMap::from(load) })
        }

        /*pub fn open() -> Result<File, Error> {
            let file = OpenOptions::new()
                .read(true)
                .create(true)
                .open(FILE_PATH)?;

            Ok(file)
        }*/

        pub fn open_append() -> Result<File, Error> {
            let file = OpenOptions::new()
                .read(true)
                .append(true)
                .create(true)
                .open(FILE_PATH)?;

            Ok(file)
        }

        pub fn open_write() -> Result<File, Error> {
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(FILE_PATH)?;

            Ok(file)
        }

        /* load tasks from file, into a object memory*/
        pub fn load_tasks() -> Result<HashMap<u32, Task>, Error> {
            let file = Todo::open_write()?;

            let mut buf_tasks: HashMap<u32, Task> = HashMap::new();
            let buf_reader= BufReader::new(file);

            for line in buf_reader.lines() {
                match line {
                    Ok(value) => {
                        let tokens: Vec<_> = value.split(",").collect();

                        let key = tokens[0].parse::<u32>().unwrap();
                        let task = Task::new(
                        key,
                        tokens[1], 
                        tokens[2].parse::<bool>().unwrap()
                        );

                        buf_tasks.insert(key, task);
                    }
                    Err(err) => {
                        eprintln!("Failed to load tasks from file: {}", err);
                        return Err(err);
                    }
                }
            }
            Ok(buf_tasks)
        }


        /* add a formated task to into the file (append to file)*/
        pub fn add(&mut self, mut task: Task) -> Result<(), Error> {
            let next_id = 
                self.tasks.keys().max().map(|max| max + 1 ).unwrap_or(1);

            task.set_id(next_id);

            let file = Todo::open_append()?;
            let mut buf_writer = BufWriter::new(file);

            let to_string = format!("{},{},{}", task.id(), task.title(), task.done());

            writeln!(buf_writer, "{}", to_string)?;

            self.tasks.insert(next_id, task);

            Ok(())
        }

        /* list tasks sorted by id or done, undone tasks, (with flags) */
        pub fn list(&self) -> bool {
            if self.tasks.is_empty() {
                return false;
            }

            let mut sorted_tasks: Vec<(&u32, &Task)> = self.tasks.iter().collect();
            sorted_tasks.sort_by_key(|(key, _)| *key );

            for (id, task) in sorted_tasks {

                if task.done() != true {
                    println!("[ ❌ ] {} - {} ", task.title(), id)
                } else {
                    println!("[ ✅ ] {} - {}", task.title(), id)
                }
            }

            true
        }
    }
}