
#![allow(nonstandard_style)]

use std::marker::PhantomData;
use crate::generics::property::{ACTIVE, DEACTIVE, Property};
use crate::generics::selections::{AdvancementRoot,AdvancementOperator,Target,AdvancementCriterion};
use crate::generics::traits::{NewTrait,GrantTrait,RevokeTrait,AdvancementOperatorTrait,TargetTrait,AdvancementTrait,AdvancementCriterionTrait};




#[derive(Debug)]
pub struct Advancement<grant_revoke,target,operator,advancement,criterion>{
    pub grant: Option<Property<bool>>,
    pub revoke: Option<Property<bool>>,
    pub target: Option<Property<Target>>,
    pub operator: Option<Property<AdvancementOperator>>,
    pub advancement: Option<Property<AdvancementRoot>>,
    pub criterion: Option<Property<AdvancementCriterion>>,

    pub state: PhantomData<(grant_revoke,target,operator,advancement,criterion)>
}

// ::new()
impl NewTrait for Advancement<DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Self;
    fn new() -> Self::Output {
        Advancement{
            grant: None,
            revoke: None,
            target: None,
            operator: None,
            advancement: None,
            criterion: None,

            state: PhantomData
        }
    }
}

// .grant()
impl<target,operator,advancement,criterion> GrantTrait for Advancement<DEACTIVE,target,operator,advancement,criterion>{
    type Output = Advancement<ACTIVE,target,operator,advancement,criterion>;
    fn grant( self) -> Self::Output {
        Advancement{
            grant: Some(Property::new().set(true)),
            revoke: self.revoke,
            target: self.target,
            operator: self.operator,
            advancement: self.advancement,
            criterion: self.criterion,

            state: PhantomData
        }
    }
}

// .revoke()
impl<target,operator,advancement,criterion> RevokeTrait for Advancement<DEACTIVE,target,operator,advancement,criterion>{
    type Output = Advancement<ACTIVE,target,operator,advancement,criterion>;
    fn revoke( self) -> Self::Output {
        Advancement{
            grant: self.grant,
            revoke: Some(Property::new().set(true)),
            target: self.target,
            operator: self.operator,
            advancement: self.advancement,
            criterion: self.criterion,

            state: PhantomData
        }
    }
}

// .target()
impl<grant_revoke,operator,advancement,criterion> TargetTrait<Target> for Advancement<grant_revoke,DEACTIVE,operator,advancement,criterion>{
    type Output = Advancement<grant_revoke,ACTIVE,operator,advancement,criterion>;

    fn target( self, value: Target) -> Self::Output {
        Advancement{
            grant: self.grant,
            revoke: self.revoke,
            target: Some(Property::new().set(value)),
            operator: self.operator,
            advancement: self.advancement,
            criterion: self.criterion,

            state: PhantomData
        }
    }
}

// .operator()
impl<grant_revoke,target,advancement,criterion> AdvancementOperatorTrait for Advancement<grant_revoke,target,DEACTIVE,advancement,criterion>{
    type Output = Advancement<grant_revoke,target,ACTIVE,advancement,criterion>;
    fn operator( self, value : AdvancementOperator) -> Self::Output {
        match value{
            AdvancementOperator::only =>{
                Advancement{
                grant: self.grant,
                revoke: self.revoke,
                target: self.target,
                operator: Some(Property::new().set(value)),
                advancement: self.advancement,
                criterion: self.criterion,

                state: PhantomData
            }
            }
            _ =>{
                Advancement{
                grant: self.grant,
                revoke: self.revoke,
                target: self.target,
                operator: Some(Property::new().set(value)),
                advancement: self.advancement,
                criterion: None,

                state: PhantomData
            }
            }
            
            
        }
    }
}

// .advancement()
impl<grant_revoke,target,operator,criterion> AdvancementTrait for Advancement<grant_revoke,target,operator,DEACTIVE,criterion>{
    type Output = Advancement<grant_revoke,target,operator,ACTIVE,criterion>;
    fn advancement( self, value : AdvancementRoot) -> Self::Output {
        Advancement{
                grant: self.grant,
                revoke: self.revoke,
                target: self.target,
                operator: self.operator,
                advancement: Some(Property::new().set(value)),
                criterion: self.criterion,

                state: PhantomData
        }
    }
}

// .criterion()
impl<grant_revoke,target,operator,advancement> AdvancementCriterionTrait for Advancement<grant_revoke,target,operator,advancement,DEACTIVE>{
    type Output = Advancement<grant_revoke,target,operator,advancement,ACTIVE>;
    fn criterion( self, value : AdvancementCriterion) -> Self::Output {
        Advancement{
                grant: self.grant,
                revoke: self.revoke,
                target: self.target,
                operator: self.operator,
                advancement: self.advancement,
                criterion: Some(Property::new().set(value)),

                state: PhantomData
        }
    }
}

//<grant_revoke,target,operator,advancement,criterion>

// Look for diagnostic::on_unimplemented for the builder trait just in case user still tried to impl .build() when compile says nuh uh