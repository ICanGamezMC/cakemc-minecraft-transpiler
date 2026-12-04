use cakemc_minecraft_transpiler::{all::*, generics::command_list::attribute::Attribute};
use cakemc_minecraft_transpiler::generics::uuid::UUID;
fn main() {
    
    let d = Attribute::new().target(Target::currect).attribute(AttributeRoot::max_health).base_set(5.0);
    println!("{:?}",d);
    // /attribute @s minecraft:generic.armor base set 5
    let e = UUID::new(109999999098794878657565867978900);
    println!("{:?}",e.unwrap().value)

    
}