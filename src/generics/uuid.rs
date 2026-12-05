//! # Minecraft's UUID System
/// # Minecraft's UUID
/// This struct helps auto implement minecrafts UUID based on either u128 input, String input, or &str.         
/// 
/// returns **`0000056c-652a-a2a7-d8cc-3b14e12d3094`** as a string as represented as Hyphenated hexadecimal format.
/// 
/// Example of creating a new UUID format with a really large number:
/// ```rust
/// let value = UUID::new(109999999098794878657565867978900);
/// println!("{:?}",value.unwrap().value)
/// ```
/// It also has built in checker modes so if you want to import an already existing uuid like
/// **`0000056c-652a-a2a7-d8cc-3b14e12d3094`** but forget a dash it will spit out an error, no panics unless ran through the .build() function.
/// 
/// To use &str you can do this:
/// ```rust
/// let value = UUID::new("0000056c-652a-a2a7-d8cc-3b14e12d3094");
/// println!("{:?}",value.unwrap().value)
/// ```
/// 
/// although its much more recommended to use standard u128 and let it auto generate your UUID.
#[derive(Debug)]
pub struct UUID{
    pub value: String,
}

impl UUID{
    pub fn new<T: UUIDInput>(value: T) -> Result<Self, String>{
        
        Self::check(value.into_uuid_format())

        


    }
    fn check(value: impl Into<String>) -> Result<Self, String>{
        let value = value.into();

        let groups: Vec<_> = value.split('-').collect();
        let lengths = [8,4,4,4,12];

        if groups.len() != 5 {
            return Err("Invalid group count".into());
        }

        for (group,expected) in groups.iter().zip(lengths){
            if group.len() != expected || !group.chars().all(|c| c.is_ascii_hexdigit())
            {
                return Err("Invalid hexadecimal format".into());
            }
        }
        Ok(Self{ value})
    }
}

//This enables generic traits for either having str, u128 or String for UUID
#[doc(hidden)]
pub trait UUIDInput{
    fn into_uuid_format(self) -> String;
}
#[doc(hidden)]
impl UUIDInput for u128{
    fn into_uuid_format(self) -> String {
        let hex = format!("{:032x}",self); // omg this :32x is amazing, tweaking out ;D
        format!("{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32],
    )
    }
}
#[doc(hidden)]
impl UUIDInput for String{
    fn into_uuid_format(self) -> String {
        self
    }
}
#[doc(hidden)]
impl UUIDInput for &str{
    fn into_uuid_format(self) -> String {
        self.to_string()
    }
}