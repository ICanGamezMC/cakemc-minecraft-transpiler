#![allow(nonstandard_style)]

use crate::generics::property::{Property,ACTIVE,DEACTIVE};
use crate::generics::traits::{NewTrait,TargetTrait,BanReasonTrait};
use std::marker::PhantomData;

#[derive(Debug)]
pub struct BanIP<target,reason>{
    pub target: Option<Property<String>>,
    pub reason: Option<Property<String>>,

    pub state: PhantomData<(target,reason)>

}

// .new()
impl NewTrait for BanIP<DEACTIVE,DEACTIVE>{
    type Output = Self;
    fn new() -> Self::Output {
        BanIP{
            target: None,
            reason: None,

            state: PhantomData
        }
    }
}

// .target()
impl<reason> TargetTrait<String> for BanIP<DEACTIVE,reason>{
    type Output = BanIP<ACTIVE,reason>;
    fn target( self, value: String) -> Self::Output {
        BanIP{
            target: Some(Property::new().set(value)),
            reason: self.reason,

            state: PhantomData
        }
    }
}

// .reason()
impl<target> BanReasonTrait for BanIP<target,DEACTIVE>{
    type Output = BanIP<target,ACTIVE>;
    fn reason( self, reason: String) -> Self::Output {
        BanIP{
            target: self.target,
            reason: Some(Property::new().set(reason)),

            state: PhantomData
        }
    }
}