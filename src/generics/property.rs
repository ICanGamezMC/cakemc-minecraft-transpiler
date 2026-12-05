//! # General properties
//! Things kept here are used generally for type safety or general capturing of generic data!               
//! Every command should implement whats in this file for it is a general component building system.

/// # Property struct
/// This struct holds a value and will be the container for all arguments from commands.
/// This is easier to implement blanket statements for all minecraft args. 
/// 
/// Use case for this:
/// ```rust
/// pub struct BanIP<target,reason>{
///     target: Option<Property<String>>,
///     reason: Option<Property<String>>,
///
///     state: PhantomData<(target,reason)>
///
/// }
/// ```
/// 
/// Most common use case for this is in any command struct
/// `Option<Property<String>>`.         
/// The reason why it's kept optional is because it will be handled by the .build() function with type safety in mind!        
/// Thats why there is also generic types with the exact name as the struct's values, keep it organized!
/// 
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

/// # Active
/// Think of this like flipping a lever for a passcode, to keep things type safe, implementation needs to
/// be in both the correct order of flips and not allow for rival levers to be flipped up.
/// 
/// Most use for this is `impl<arg> TargetTrait<String> for Command<DEACTIVE,arg>` the `Command<DEACTIVE,arg>` 
/// checks for values that are not active in that type and after it will output something like:
/// 
/// ```rust
/// type Output = Command<ACTIVE,arg>;
/// ```
/// 
/// This is the same for DEACTIVE struct too
#[derive(Debug)]
pub struct ACTIVE;

/// # DEACTIVE
/// Think of this like flipping a lever for a passcode, to keep things type safe, implementation needs to
/// be in both the correct order of flips and not allow for rival levers to be flipped up.
/// 
/// Most use for this is `impl<arg> TargetTrait<String> for Command<DEACTIVE,arg>` the `Command<DEACTIVE,arg>` 
/// checks for values that are not active in that type and after it will output something like:
/// 
/// ```rust
/// type Output = Command<ACTIVE,arg>;
/// ```
/// 
/// This is the same for ACTIVE struct too

#[derive(Debug)]
pub struct DEACTIVE;