#![doc(hidden)]

// End everything in this file with Trait for distiguishing because people won't be using these.
// only for internal use!

// also why use both #[doc(hidden)] and #![doc(hidden)] is to act like a 
// catch all for auto correct in vscode and for any IDE that might skip that main file in the header and makes auto correcting impossible for hypothetical other IDEs
use crate::generics::selections::{
AdvancementOperator,
AdvancementRoot,
AdvancementCriterion,
AttributeRoot,
ValueModifier
};

use crate::generics::uuid::UUID;




// Every command needs this otherwise init won't work :(
#[doc(hidden)]
pub trait NewTrait {
   type Output;

   fn new() -> Self::Output;
}

//Default impl for at 
#[doc(hidden)]
pub trait AtTrait<T> {
    type Output;

    fn at( self, value: T) -> Self::Output;
}

#[doc(hidden)]
pub trait AmountTrait<T> {
    type Output;

    fn amount( self, value: T) -> Self::Output;
}

#[doc(hidden)]
pub trait TargetTrait<T>{
    type Output;

    fn target( self, value: T) -> Self::Output;
}

#[doc(hidden)]
pub trait DamageTypeTrait<T>{
    type Output;

    fn damage_type( self, value: T) -> Self::Output;
}

#[doc(hidden)]
pub trait ByTrait<T>{
    type Output;

    fn by( self, value: T) -> Self::Output;
}

#[doc(hidden)]
pub trait FromTrait<T>{
    type Output;

    fn from( self, value: T) -> Self::Output;
}




// this is for advancement
#[doc(hidden)]
pub trait GrantTrait{
    type Output;
    
    fn grant( self) -> Self::Output;
}
// this is for advancement
#[doc(hidden)]
pub trait RevokeTrait{
    type Output;
    
    fn revoke( self) -> Self::Output;
}

// this is for advancement
#[doc(hidden)]
pub trait AdvancementOperatorTrait{
    type Output;
    fn operator( self, value : AdvancementOperator) -> Self::Output;
}
// this is for advancement
#[doc(hidden)]
pub trait AdvancementTrait{
    type Output;
    fn advancement( self, value : AdvancementRoot) -> Self::Output;
}
// this is for advancement
#[doc(hidden)]
pub trait AdvancementCriterionTrait{
    type Output;
    fn criterion( self, value : AdvancementCriterion) -> Self::Output;
}




//This is for attribute
#[doc(hidden)]
pub trait AttributeTrait{
    type Output;
    fn attribute( self, value : AttributeRoot) -> Self::Output;
}

//This is for attribute
#[doc(hidden)]
pub trait AttributeGetTrait{
    type Output;
    fn get( self,  scale : Option<f32> ) -> Self::Output;
}
//This is for attribute
#[doc(hidden)]
pub trait AttributeBaseGetTrait{
    type Output;
    fn base_get( self,  scale : Option<f32>) -> Self::Output;
}
//This is for attribute
#[doc(hidden)]
pub trait AttributeBaseSetTrait{
    type Output;
    fn base_set( self,  value : f32) -> Self::Output;
}
//This is for attribute
#[doc(hidden)]
pub trait AttributeModifierAddTrait{
    type Output;
    fn modifier_add( self,  uuid : UUID, name: String, value: f32, modifier: ValueModifier) -> Self::Output; 
}
//This is for attribute
#[doc(hidden)]
pub trait AttributeModifierRemoveTrait{
    type Output;
    fn modifier_remove( self, uuid: UUID) -> Self::Output;
}
//This is for attribute
#[doc(hidden)]
pub trait AttributeModifierValueGetTrait{
    type Output;
    fn modifier_value_get( self, uuid: UUID, scale: Option<f32>) -> Self::Output;
}

//This is for ban
#[doc(hidden)]
pub trait BanReasonTrait{
    type Output;
    fn reason( self, reason: String) -> Self::Output;
}


//This is for bossbar
#[doc(hidden)]
pub trait BossbarID{} // This is like a tagging system where it accepts all thats tagged in it :3


//This is for bossbar maybe other commands
#[doc(hidden)]
pub trait AddTrait<T>{
    type Output;
    fn add( self, value: T) -> Self::Output;
}

//This is for bossbar maybe other commands
#[doc(hidden)]
pub trait GetTrait<T>{
    type Output;
    fn get( self, value: T) -> Self::Output;
}

//This is for bossbar
#[doc(hidden)]
pub trait BossbarListTrait<T>{
    type Output;
    fn get( self) -> Self::Output;
}

//This is for bossbar maybe other commands
#[doc(hidden)]
pub trait RemoveTrait<T>{
    type Output;
    fn remove( self, value: T) -> Self::Output;
}

//This is for bossbar maybe other commands
#[doc(hidden)]
pub trait SetTrait<T>{
    type Output;
    fn set( self, value: T) -> Self::Output;
}








// how to impl
// Command::Damage.amount(2).target(Target::nearest_player).build()