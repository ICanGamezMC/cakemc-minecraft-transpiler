
pub mod generics;




pub mod all{
    pub use crate::generics::traits::*;
    pub use crate::generics::selections::*;
    pub use crate::generics::command_list::damage::Damage;
    pub use crate::generics::command_list::advancement::Advancement;
    pub use crate::generics::command_list::attribute::Attribute;
    pub use crate::generics::command_list::ban::Ban;
    pub use crate::generics::command_list::ban_ip::BanIP;
}