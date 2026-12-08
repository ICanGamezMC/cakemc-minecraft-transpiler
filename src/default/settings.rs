

pub struct Settings{
    pub namespace: String,
}

impl Default for Settings{
    fn default() -> Self {
        Self { 
            namespace: String::from("minecraft")
        }
    }
}