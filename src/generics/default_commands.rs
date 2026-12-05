#![allow(non_upper_case_globals)]
use crate::generics::command_list::attribute::Attribute;
use crate::generics::property::DEACTIVE;
use std::marker::PhantomData;

// This right now makes defaults for structs, just see the .new() methods and it should almost look like an exact copy of this.
// just the lazy man's way of saying, eh close enough to code and skip the builder method.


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