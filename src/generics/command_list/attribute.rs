#![allow(nonstandard_style)]
use std::marker::PhantomData;
use crate::generics::property::{DEACTIVE,ACTIVE, Property};
use crate::generics::selections::{Target,AttributeRoot,AttributeModifier,ValueModifier};
use crate::generics::traits::{TargetTrait,NewTrait,AttributeTrait,AttributeBaseGetTrait,AttributeGetTrait,AttributeBaseSetTrait,AttributeModifierAddTrait,
AttributeModifierRemoveTrait,AttributeModifierValueGetTrait
};
use crate::generics::uuid::UUID;

#[derive(Debug)]
pub struct Attribute<target,attribute,value,uuid,name,modifier>{
    pub target: Option<Property<Target>>,
    pub attribute: Option<Property<AttributeRoot>>,
    pub value: Option<Property<f32>>, // change to own number system between i32 and f32
    pub uuid: Option<Property<UUID>>,
    pub name: Option<Property<String>>,
    pub modifier: Option<Property<AttributeModifier>>,
    pub scale: Option<Property<f32>>,
    pub value_modifier: Option<Property<ValueModifier>>,

    pub state: PhantomData<(target,attribute,value,uuid,name,modifier)>
}

// ::new()
impl NewTrait for Attribute<DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Self;
    fn new() -> Self::Output {
        Attribute{
            target: None,
            attribute: None,
            value: None,
            uuid: None,
            name: None,
            modifier: None,
            scale: None,
            value_modifier: None,

            state: PhantomData
        }
    }
}

// .target()
impl<attribute,value,uuid,name,modifier> TargetTrait<Target> for Attribute<DEACTIVE,attribute,value,uuid,name,modifier>{
    type Output = Attribute<ACTIVE,attribute,value,uuid,name,modifier>;
    fn target( self, value: Target) -> Self::Output {
        Attribute{
            target: Some(Property::new().set(value)),
            attribute: self.attribute,
            value: self.value,
            uuid: self.uuid,
            name: self.name,
            modifier: self.modifier,
            scale: self.scale,
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
} 

// .attribute()
impl<target,value,uuid,name,modifier> AttributeTrait for Attribute<target,DEACTIVE,value,uuid,name,modifier>{
    type Output = Attribute<target,ACTIVE,value,uuid,name,modifier>;
    fn attribute( self, value : AttributeRoot) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: Some(Property::new().set(value)),
            value: self.value,
            uuid: self.uuid,
            name: self.name,
            modifier: self.modifier,
            scale: self.scale,
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
}
// below is the branching states of attribute

// .base_get()
impl AttributeBaseGetTrait for Attribute<ACTIVE,ACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Attribute<ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE>;
    fn base_get( self,  scale : Option<f32>) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: self.attribute,
            value: self.value,
            uuid: self.uuid,
            name: self.name,
            modifier: Some(Property::new().set(AttributeModifier::base_get)),
            scale: scale.map(|value| Property::new().set(value)), // use map when optional
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
}

// .get()
impl AttributeGetTrait for Attribute<ACTIVE,ACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Attribute<ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE>;
    fn get( self,  scale : Option<f32> ) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: self.attribute,
            value: self.value,
            uuid: self.uuid,
            name: self.name,
            modifier: Some(Property::new().set(AttributeModifier::get)),
            scale: scale.map(|value| Property::new().set(value)),
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
}

// .base_set()
impl AttributeBaseSetTrait for Attribute<ACTIVE,ACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Attribute<ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE>;
    fn base_set( self,  value : f32 ) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: self.attribute,
            value: Some(Property::new().set(value)),
            uuid: self.uuid,
            name: self.name,
            modifier: Some(Property::new().set(AttributeModifier::base_set)),
            scale: self.scale,
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
}

// .modifier_add()
impl AttributeModifierAddTrait for Attribute<ACTIVE,ACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Attribute<ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE>;
    fn modifier_add( self,  uuid : UUID, name: String, value: f32, modifier: ValueModifier) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: self.attribute,
            value: Some(Property::new().set(value)),
            uuid: Some(Property::new().set(uuid)),
            name: Some(Property::new().set(name)),
            modifier: Some(Property::new().set(AttributeModifier::modifier_add)),
            scale: self.scale,
            value_modifier: Some(Property::new().set(modifier)),

            state: PhantomData
        }
    }
}

// .modifier_remove()
impl AttributeModifierRemoveTrait for Attribute<ACTIVE,ACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Attribute<ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE>;
    fn modifier_remove( self, uuid: UUID) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: self.attribute,
            value: self.value,
            uuid: Some(Property::new().set(uuid)),
            name: self.name,
            modifier: Some(Property::new().set(AttributeModifier::modifier_remove)),
            scale: self.scale,
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
}

// .modifier_value_get()
impl AttributeModifierValueGetTrait for Attribute<ACTIVE,ACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Attribute<ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE,ACTIVE>;
    fn modifier_value_get( self, uuid: UUID, scale: Option<f32>) -> Self::Output {
        Attribute{
            target: self.target,
            attribute: self.attribute,
            value: self.value,
            uuid: Some(Property::new().set(uuid)),
            name: self.name,
            modifier: Some(Property::new().set(AttributeModifier::modifier_value_get)),
            scale: scale.map(|value| Property::new().set(value)),
            value_modifier: self.value_modifier,

            state: PhantomData
        }
    }
}

//<target,attribute,value,uuid,name,modifier>