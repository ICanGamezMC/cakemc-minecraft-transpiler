#![allow(nonstandard_style)]

use crate::generics::property::{Property,ACTIVE,DEACTIVE};
use crate::generics::selections::Target;
use crate::generics::traits::{NewTrait,TargetTrait,BanReasonTrait};
use std::marker::PhantomData;

#[derive(Debug)]
pub struct Ban<target,reason>{
    pub target: Option<Property<Target>>,
    pub reason: Option<Property<String>>,

    pub state: PhantomData<(target,reason)>

}

// .new()
impl NewTrait for Ban<DEACTIVE,DEACTIVE>{
    type Output = Self;
    fn new() -> Self::Output {
        Ban{
            target: None,
            reason: None,

            state: PhantomData
        }
    }
}

// .target()
impl<reason> TargetTrait<Target> for Ban<DEACTIVE,reason>{
    type Output = Ban<ACTIVE,reason>;
    fn target( self, value: Target) -> Self::Output {
        Ban{
            target: Some(Property::new().set(value)),
            reason: self.reason,

            state: PhantomData
        }
    }
}

// .reason()
impl<target> BanReasonTrait for Ban<target,DEACTIVE>{
    type Output = Ban<target,ACTIVE>;
    fn reason( self, reason: String) -> Self::Output {
        Ban{
            target: self.target,
            reason: Some(Property::new().set(reason)),

            state: PhantomData
        }
    }
}