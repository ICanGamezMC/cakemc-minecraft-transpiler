
use crate::generics::command_list::attribute::Attribute;
use crate::generics::property::DEACTIVE;
use std::marker::PhantomData;

#[allow(non_upper_case_globals)]
pub const attribute : Attribute<DEACTIVE, DEACTIVE, DEACTIVE, DEACTIVE, DEACTIVE, DEACTIVE> = Attribute{
    target: None,
        attribute: None,
        value: None,
        uuid: None,
        name: None,
        modifier: None,
        scale: None,
        value_modifier: None,

        state: PhantomData
};