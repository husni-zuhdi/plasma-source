use std::hash::Hash;

pub mod fuel_types;
pub mod spectras;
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

#[derive(Debug)]
pub enum PhysicsError {
    ReactionNotOccured,
}

#[derive(Debug)]
pub enum ComputeError {
    ValueError(String),
}
