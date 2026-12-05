#![allow(nonstandard_style)]
use crate::generics::property::Property;
use crate::generics::property::ACTIVE;
use crate::generics::property::DEACTIVE;
use crate::generics::traits::{AtTrait,NewTrait,AmountTrait,TargetTrait,DamageTypeTrait,ByTrait,FromTrait};
use std::marker::PhantomData;
use crate::generics::selections::*;

// possibly impl between 2 dif structs for each branch possibly struct for each state? macros ;)



#[derive(Debug)]
pub struct Damage<amount,target,damage_type,att,by,from>{
    pub amount: Option<Property<i32>>,
    pub target: Option<Property<Target>>,
    pub damage_type: Option<Property<DamageType>>,
    pub at: Option<Property<Location>>,
    pub by: Option<Property<Target>>,
    pub from: Option<Property<DamageCause>>,

    pub state: PhantomData<(amount,target,damage_type,att,by,from)>
}


// new()
impl NewTrait for Damage<DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Self;
    fn new() -> Self::Output {
        Damage{
            target: None,
            amount: None,
            damage_type: None,
            at: None, // should dissallow by and from
            by: None, // should dissallow at
            from: None,
            state: PhantomData
        }
    }
}

// at()
impl<amount,target,damage_type> AtTrait<Location> for Damage<amount,target,damage_type,DEACTIVE,DEACTIVE,DEACTIVE>{

    type Output = Damage<amount,target,damage_type,ACTIVE,ACTIVE,ACTIVE>;

    fn at( self, value: Location) -> Self::Output {
        Damage{
            target: self.target,
            amount: self.amount,
            damage_type: self.damage_type,
            at: Some(Property::new().set(value)),
            by: self.by,
            from: self.from,
            state: PhantomData
        }
    }
}
// .amount
impl<target,damage_type,att,by,from> AmountTrait<i32> for Damage<DEACTIVE,target,damage_type,att,by,from>{
    type Output = Damage<ACTIVE,target,damage_type,att,by,from>;
    fn amount( self, value: i32) -> Self::Output {
        Damage{
            target: self.target,
            amount: Some(Property::new().set(value)),
            damage_type: self.damage_type,
            at: self.at,
            by: self.by,
            from: self.from,
            state: PhantomData
        }
    }
}
// .target()
impl<amount,damage_type,att,by,from> TargetTrait<Target> for Damage<amount,DEACTIVE,damage_type,att,by,from>{
    type Output = Damage<amount,ACTIVE,damage_type,att,by,from>;
    fn target( self, value: Target) -> Self::Output {
        Damage{
            target: Some(Property::new().set(value)),
            amount: self.amount,
            damage_type: self.damage_type,
            at: self.at,
            by: self.by,
            from: self.from,
            state: PhantomData
        }
    }
}

// .damage_type()
impl<amount,target,att,by,from> DamageTypeTrait<DamageType> for Damage<amount,target,DEACTIVE,att,by,from>{
    type Output = Damage<amount,target,ACTIVE,att,by,from>;
    fn damage_type( self, value: DamageType) -> Self::Output {
        Damage{
            target: self.target,
            amount: self.amount,
            damage_type: Some(Property::new().set(value)),
            at: self.at,
            by: self.by,
            from: self.from,
            state: PhantomData
        }
    }
}
// .by()
impl<amount,target,damage_type,from> ByTrait<Target> for Damage<amount,target,damage_type,DEACTIVE,DEACTIVE,from>{
    type Output = Damage<amount,target,damage_type,ACTIVE,ACTIVE,from>;
    fn by( self, value: Target) -> Self::Output {
        Damage{
            target: self.target,
            amount: self.amount,
            damage_type: self.damage_type,
            at: self.at,
            by: Some(Property::new().set(value)),
            from: self.from,
            state: PhantomData
        }
    }
}

// .from()
impl<amount,target,damage_type,att,by>  FromTrait<DamageCause> for Damage<amount,target,damage_type,att,by,DEACTIVE> {
    type Output = Damage<amount,target,damage_type,att,by,ACTIVE> ;
    fn from( self, value: DamageCause) -> Self::Output {
        Damage{
            target: self.target,
            amount: self.amount,
            damage_type: self.damage_type,
            at: self.at,
            by: self.by,
            from: Some(Property::new().set(value)),
            state: PhantomData
        }
    }
}



//<amount,target,damage_type,att,by,from> 
//is standard formatting for this file