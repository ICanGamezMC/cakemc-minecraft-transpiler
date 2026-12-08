#![allow(nonstandard_style)]
use crate::generics::property::{Property,ACTIVE,DEACTIVE};
use crate::generics::selections::{Target,BossbarOperation,BossbarSetOperation,BossbarColor,BossbarStyle};
use crate::generics::traits::{NewTrait,TargetTrait,AddTrait};
use crate::generics::id_system::{BossbarIDInput, ResourceLocationError};
use std::marker::PhantomData;
use crate::generics::id_system::minecraft_resource_location_checker;

// this might have a ton of states at the beginning, cause just in case minecraft want to add another darn branch to this already heavy command lol
// this is also first use of both macros and impl not entirely on the struct itself for ease of use on the ID part of bossbars.
#[derive(Debug)]
pub struct Bossbar<operation,set,id,name,max,style,color,targets,value,visible>{ // use extra set parameter for either it enabled for shared traits with max,targets,value, or visible
    pub operation: Option<Property<BossbarOperation>>,
    pub set: Option<Property<BossbarSetOperation>>,
    pub id: Option<Property<String>>,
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


impl<T,set,name,max,style,color,targets,value,visible> AddTrait<T> for Bossbar<DEACTIVE,set,DEACTIVE,name,max,style,color,targets,value,visible>
where
    T: BossbarIDInput + 'static, //This should accept generics lol

{
    type Output = Bossbar<ACTIVE,set,ACTIVE,name,max,style,color,targets,value,visible>;
    #[track_caller] // This should bubble up into checking id with the .check func.
    fn add( self, value: T) -> Self::Output {
        let value = value.convert_to_bossbarid().check().id.value.unwrap();
        Bossbar{
            operation: self.operation,
            set: self.set,
            id: Some(Property::new().set(value)),
            name:self.name,
            max:self.max,
            style:self.style,
            color:self.color,
            targets:self.targets,
            value:self.value,
            visible:self.visible,

            state: PhantomData
        }
    }
}


//<operation,set,id,name,max,style,color,targets,value,visible>
