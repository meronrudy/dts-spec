#![deny(warnings)]
#![forbid(unsafe_code)]

use crate::units::*;
use uom::si::{
    electric_current::ampere, electric_potential::volt, electrical_conductance::siemens,
    length::meter, time::second, velocity::meter_per_second,
};

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Unit {
    Second,
    Meter,
    MeterPerSecond,
    Volt,
    Siemens,
    Ampere,
    Unitless,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Quantity {
    pub value: f64,
    pub unit: Unit,
}

pub trait ToUom {
    fn to_time(self) -> Option<Time>;
    fn to_length(self) -> Option<Length>;
    fn to_velocity(self) -> Option<Velocity>;
    fn to_volt(self) -> Option<Volt>;
    fn to_siemens(self) -> Option<Siemens>;
    fn to_ampere(self) -> Option<Ampere>;
}

pub trait FromUom<T> {
    fn from_uom(v: T) -> Quantity;
}

impl ToUom for Quantity {
    fn to_time(self) -> Option<Time> {
        match self.unit {
            Unit::Second => Some(Time::new::<second>(self.value)),
            _ => None,
        }
    }
    fn to_length(self) -> Option<Length> {
        match self.unit {
            Unit::Meter => Some(Length::new::<meter>(self.value)),
            _ => None,
        }
    }
    fn to_velocity(self) -> Option<Velocity> {
        match self.unit {
            Unit::MeterPerSecond => Some(Velocity::new::<meter_per_second>(self.value)),
            _ => None,
        }
    }
    fn to_volt(self) -> Option<Volt> {
        match self.unit {
            Unit::Volt => Some(Volt::new::<volt>(self.value)),
            _ => None,
        }
    }
    fn to_siemens(self) -> Option<Siemens> {
        match self.unit {
            Unit::Siemens => Some(Siemens::new::<siemens>(self.value)),
            _ => None,
        }
    }
    fn to_ampere(self) -> Option<Ampere> {
        match self.unit {
            Unit::Ampere => Some(Ampere::new::<ampere>(self.value)),
            _ => None,
        }
    }
}

impl FromUom<Time> for Quantity {
    fn from_uom(v: Time) -> Quantity {
        Quantity { value: v.get::<second>(), unit: Unit::Second }
    }
}
impl FromUom<Length> for Quantity {
    fn from_uom(v: Length) -> Quantity {
        Quantity { value: v.get::<meter>(), unit: Unit::Meter }
    }
}
impl FromUom<Velocity> for Quantity {
    fn from_uom(v: Velocity) -> Quantity {
        Quantity { value: v.get::<meter_per_second>(), unit: Unit::MeterPerSecond }
    }
}
impl FromUom<Volt> for Quantity {
    fn from_uom(v: Volt) -> Quantity {
        Quantity { value: v.get::<volt>(), unit: Unit::Volt }
    }
}
impl FromUom<Siemens> for Quantity {
    fn from_uom(v: Siemens) -> Quantity {
        Quantity { value: v.get::<siemens>(), unit: Unit::Siemens }
    }
}
impl FromUom<Ampere> for Quantity {
    fn from_uom(v: Ampere) -> Quantity {
        Quantity { value: v.get::<ampere>(), unit: Unit::Ampere }
    }
}
