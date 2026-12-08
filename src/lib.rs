//! # Introduction
//! This crate is about converting rust syntax into general minecraft commands.
//! The main goal is to create syntax generalized towards minecraft's own commands and to have cross version
//! compatibility. 
//! 
//! This will be split up into 3 parts:
//! * Builder logic
//! * Registry
//! * Compiler
//! 
//! Each part should work together, but users of this crate will only use the the commands from the builder logic, the entire registry, and only the .build() function for the compiler.
//! 
//! 
//! 
//! 
pub mod generics;
pub mod default;



pub mod all{
    pub use crate::generics::traits::*;
    pub use crate::generics::selections::*;
    pub use crate::generics::command_list::damage::Damage;
    pub use crate::generics::command_list::advancement::Advancement;
    pub use crate::generics::command_list::attribute::Attribute;
    pub use crate::generics::command_list::ban::Ban;
    pub use crate::generics::command_list::ban_ip::BanIP;
    pub use crate::generics::command_list::bossbar::Bossbar;
}

pub mod minecraft_commands{
    pub use crate::generics::traits::*;
    pub use crate::generics::default_commands::attribute;
}