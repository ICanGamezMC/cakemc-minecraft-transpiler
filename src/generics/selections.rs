#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum Target{
    currect,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum DamageType{
    generic,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum Location{
    plains,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum DamageCause{
    player,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum AdvancementRoot{
    game,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum AdvancementOperator{
    from,
    through,
    until,
    only,
    everything,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum AdvancementCriterion{

}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum AttributeRoot{
    max_health
}

#[derive(Debug)]
#[allow(nonstandard_style)]
#[doc(hidden)]
pub enum AttributeModifier{
    get,
    base_get,
    base_set,
    modifier_add,
    modifier_remove,
    modifier_value_get,
}

// This one is important for every mult value
#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum ValueModifier{
    add,
    multiply,
    multiply_base,
}


#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum BossbarOperation{
    add,
    get,
    list,
    remove,
    set,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum BossbarSetOperation{
    color,
    max,
    name,
    players,
    style,
    value,
    visible,
}


#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum BossbarColor{
    blue,
    green,
    pink,
    purple,
    red,
    white,
    yellow,
}

#[derive(Debug)]
#[allow(nonstandard_style)]
pub enum BossbarStyle{
    notched_6,
    notched_10,
    notched_12,
    notched_20,
    progress
}
