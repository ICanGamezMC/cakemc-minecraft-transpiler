#![allow(nonstandard_style)]
use crate::generics::property::{Property,ACTIVE,DEACTIVE};
use crate::generics::selections::{Target,BossbarOperation,BossbarSetOperation,BossbarColor,BossbarStyle};
use crate::generics::traits::{NewTrait,TargetTrait,BossbarID};
use std::marker::PhantomData;


// this might have a ton of states at the beginning, cause just in case minecraft want to add another darn branch to this already heavy command lol
// this is also first use of both macros and impl not entirely on the struct itself for ease of use on the ID part of bossbars.
pub struct Bossbar<operation,set,id,name,max,style,color,targets,value,visible>{ // use extra set parameter for either it enabled for shared traits with max,targets,value, or visible
    pub operation: Option<Property<BossbarOperation>>,
    pub set: Option<Property<BossbarSetOperation>>,
    pub id: Option<Property<Box<dyn BossbarID>>>,
    pub name: Option<Property<String>>,
    pub max: Option<Property<u32>>,
    pub style: Option<Property<BossbarStyle>>,
    pub color: Option<Property<BossbarColor>>, // color is weird cause it uses boss_bar_color instead of the default minecraft color
    pub targets: Option<Property<Target>>,
    pub value: Option<Property<u32>>,
    pub visible: Option<Property<bool>>,

    state: PhantomData<(operation,set,id,name,max,style,color,targets,value,visible)>
}

impl NewTrait for Bossbar<DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE,DEACTIVE>{
    type Output = Self;
    fn new() -> Self::Output {
        Bossbar{
            operation: None,
            set: None,
            id: None,
            name:None,
            max:None,
            style:None,
            color:None,
            targets:None,
            value:None,
            visible:None,

            state: PhantomData
        }
    }
}
