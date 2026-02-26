use std::hash::Hash;

pub mod fuel_types;
pub mod point_source;
pub mod stats;

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
pub enum Reaction {
    DD,
    DT,
    TT,
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
pub enum Isotope {
    Deuterium,
    Tritium,
}

pub struct Fuel {
    isotope: Isotope,
    atom_fraction: f64,
}

pub enum PhysicsError {
    ReactionNotOccured,
}

pub enum ComputeError {
    ValueError(String),
}
