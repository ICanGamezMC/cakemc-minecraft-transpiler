


#[derive(Debug)]
pub struct Property<T> {
    pub value: Option<T>,
}

impl<T> Property<T> {
    pub fn new() -> Self{
        Self{
            value: None
        }
    }
    pub fn set(self, value: T) -> Self {
        Self { 
            value: Some(value) 
        }
    }
    //This might get removed because its useless
    pub fn is_used(&self) -> bool {
        self.value.is_some()
    }
}

#[derive(Debug)]
pub struct ACTIVE;
#[derive(Debug)]
pub struct DEACTIVE;