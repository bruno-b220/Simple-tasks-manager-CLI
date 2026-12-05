pub mod lib {
    //pub struct TaskKey(u32);
    pub struct Task {
        id: u32,
        title: String,
        done: bool,
    }

    impl Task {
        pub fn new(id: u32, title: &str, done: bool) -> Self {
            Self { id: id, title: String::from(title), done: done }
        }

        pub fn id(&self) -> u32 { 
            return self.id; 
        }
        pub fn title(&self) -> String { 
            return self.title.clone(); 
        }
        pub fn done(&self) -> bool { 
            return self.done; 
        }

        pub fn set_id(&mut self, id: u32) {
            self.id = id;
        }
    }
}