//! # Minecraft's Not so secret ID system
//! 
//! Minecraft uses multiple ids for stuff like registering scoreboards or bossbars or literally anything, this should help in this case!
//! Basically this file will try to generalize this wiki https://minecraft.wiki/w/Argument_types#resource_location but some generics like minecraft:resource
//! and minecraft:component might need to be split off more.
//! 

use core::fmt;
use core::error::Error;
use std::panic::Location;
use crate::generics::property::Property;
use crate::default::settings::Settings;
// Its going to impl string because it will build from itself.
#[derive(Debug)]
pub struct BossbarID{
    pub id: Property<String>
}

impl BossbarID{
    pub fn new() -> BossbarID{
        BossbarID{
            id: Property::new().set(String::new())
        }
    }
    #[track_caller]
    // and because we cannot trust people to make valid id's we will give the default "minecraft: ID" namespace
    pub fn check(self)->BossbarID{
        let current = self.id.value.as_deref().unwrap_or("");
        match minecraft_resource_location_checker(&current.to_string()){
            Ok(value) => BossbarID { id: Property::new().set(value)},
            Err(err) => panic!("{err}")
        }
    }

    
}
// same trick in UUID but a bit dif as this applied to the end result for bossbar struct
#[doc(hidden)]
pub trait BossbarIDInput {
    fn convert_to_bossbarid(self)->BossbarID;
}

impl BossbarIDInput for BossbarID{
    fn convert_to_bossbarid(self)->BossbarID {
        self
    }
}

impl BossbarIDInput for &'static str {
    fn convert_to_bossbarid(self) -> BossbarID {
        BossbarID {
            id: Property::new().set(self.to_string()),
        }
    }
}

impl BossbarIDInput for String {
    fn convert_to_bossbarid(self) -> BossbarID {
        BossbarID {
            id: Property::new().set(self),
        }
    }
}








// Generalize for minecraft ID checks
// must take in string only 

// also this generalizes like a bunch of id's like minecraft:test 
#[derive(Debug, Clone, Copy, PartialEq,Eq)]
pub enum ResourceLocationError {
    MissingResourcePath {
        locate: &'static Location<'static>,
    },
    IllegalChars {
        locate: &'static Location<'static>,
    },
    FatalProgramError {
        locate: &'static Location<'static>,
    },
}

//This is reosurce location for each error type in said resource manager :3
impl ResourceLocationError {
    fn locate(&self) -> &'static Location<'static> {
        match self {
            ResourceLocationError::MissingResourcePath { locate }
            | ResourceLocationError::IllegalChars { locate }
            | ResourceLocationError::FatalProgramError { locate } => locate,
        }
    }
}


// impl super pretty errors for my eyes to water
impl fmt::Display for ResourceLocationError{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let loco = self.locate();
        match self{
            ResourceLocationError::FatalProgramError {..}=> {
                write!(f,"
\x1b[0;91;49mFATAL ERROR unrecoverable for the program.\x1b[0;39;49m
Location found at {}:{}:{}",loco.file(),loco.line(),loco.column()) // if this shows up your screwed
            }
            ResourceLocationError::IllegalChars {..} => {
                write!(f,"
\x1b[0;91;49mIllegal characters for this line: {} in file: {}.\x1b[0;39;49m
\x1b[0;93;49mTry removing characters such as ~ or 🎄\x1b[0;39;49m
                ",loco.line(),loco.file())
            }
            ResourceLocationError::MissingResourcePath {..}=> {
                write!(f,"
\x1b[0;91;49mNo resource location for this line: {} in file: {}.\x1b[0;39;49m
\x1b[0;93;49mTry inputing either a string or a data type relating to the function.\x1b[0;39;49m
                ",loco.line(),loco.file())
            }
        }
    }
}
impl Error for ResourceLocationError {}

#[track_caller]
pub fn minecraft_resource_location_checker(id : &String)->Result<String,ResourceLocationError>{
    let loco = Location::caller();
    let id = id.trim();

    if !id.contains(":") && !id.is_empty() && id.chars().all(|c| matches!(c,'a'..='z'|'0'..='9'|'_'|'-'|'.')){
        Ok(format!("{}:{}",Settings::default().namespace,id))
    }else if !id.chars().any(char::is_lowercase) && !id.is_empty() && id.chars().all(|c| matches!(c,'a'..='z'|'0'..='9'|'_'|'-'|'.')){
        Ok(id.to_ascii_lowercase())
    }else if id.is_empty(){
        Err(ResourceLocationError::MissingResourcePath { locate: loco })
    }else if !id.is_empty() && !id.chars().all(|c| matches!(c,'a'..='z'|'0'..='9'|'_'|'-'|'.')){
        Err(ResourceLocationError::IllegalChars { locate: loco })
    }else{
        Err(ResourceLocationError::FatalProgramError { locate: loco })
    }
}

