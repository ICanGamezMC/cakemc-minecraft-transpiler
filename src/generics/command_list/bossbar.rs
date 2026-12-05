#![allow(nonstandard_style)]
use crate::generics::property::{Property,ACTIVE,DEACTIVE};
use crate::generics::selections::{Target};
use crate::generics::traits::{NewTrait,TargetTrait};
use std::marker::PhantomData;


// this might have a ton of states at the beginning, cause just in case minecraft want to add another darn branch to this already heavy command lol
pub struct Bossbar<operation,set,id,name,max,style,color,targets,value,visible>{ // use extra set parameter for either it enabled for shared traits with max,targets,value, or visible
    pub operation: Option<Property<>>,
    pub id: Option<Property<>>,
    pub name: Option<Property<>>,
    pub max: Option<Property<>>,
    pub style: Option<Property<>>,
    pub color: Option<Property<>>, // color is weird cause it uses boss_bar_color
    pub targets: Option<Property<Target>>,
    pub value: Option<Property<>>,
    pub visible: Option<Property<bool>>,
}