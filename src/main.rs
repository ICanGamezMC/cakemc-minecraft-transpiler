use cakemc_minecraft_transpiler::all::{AttributeRoot, Target};
use cakemc_minecraft_transpiler::minecraft_commands::*;
use cakemc_minecraft_transpiler::generics::uuid::UUID;
fn main() {
    
    let d = attribute.attribute(AttributeRoot::max_health).target(Target::current);
    println!("{:?}",d);
    // /attribute @s minecraft:generic.armor base set 5
    let e = UUID::new(109999999098794878657565867978900);
    println!("{:?}",e.unwrap().value)

    
}