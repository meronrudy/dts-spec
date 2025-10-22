#![deny(warnings)]
#![forbid(unsafe_code)]

use uom::si::f64 as si64;

pub type Time = si64::Time;
pub type Length = si64::Length;
pub type Velocity = si64::Velocity;
pub type Volt = si64::ElectricPotential;
pub type Siemens = si64::ElectricalConductance;
pub type Ampere = si64::ElectricCurrent;

pub mod symbols {
    pub use uom::si::electric_current::ampere;
    pub use uom::si::electric_potential::volt;
    pub use uom::si::electrical_conductance::siemens;
    pub use uom::si::length::meter;
    pub use uom::si::time::second;
    pub use uom::si::velocity::meter_per_second;
}

pub use symbols as units;
