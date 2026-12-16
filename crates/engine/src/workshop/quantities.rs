//! Explicit SI quantities and identifiers; no implicit dimension conversions.
//!
//! Profile-specific input bounds are separate from physical quantity types.
//! In particular, signed transfer energy is distinct from a nonnegative store.
//!
//! ```compile_fail
//! use engine::workshop::{Energy, Power};
//! let _ = Energy::new(1.0).unwrap() + Power::new(2.0).unwrap();
//! ```
//! ```compile_fail
//! use engine::workshop::AbsoluteTemperature;
//! let t = AbsoluteTemperature::new(300.0).unwrap();
//! let _ = t + t;
//! ```
//! ```compile_fail
//! use engine::workshop::{BodyId, NodeId};
//! fn body(_: BodyId) {}
//! body(NodeId::new(1));
//! ```

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityError {
    NonFinite,
    OutOfDomain,
}

macro_rules! id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u32);

        impl $name {
            pub const fn new(value: u32) -> Self {
                Self(value)
            }

            pub const fn get(self) -> u32 {
                self.0
            }
        }
    };
}

id!(NodeId);
id!(BranchId);
id!(BodyId);
id!(ReservoirId);
id!(BlockId);

macro_rules! quantity {
    ($name:ident, $valid:expr) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            pub fn new(value: f64) -> Result<Self, QuantityError> {
                if !value.is_finite() {
                    return Err(QuantityError::NonFinite);
                }
                if !($valid)(value) {
                    return Err(QuantityError::OutOfDomain);
                }
                Ok(Self(if value == 0.0 { 0.0 } else { value }))
            }

            pub const fn get(self) -> f64 {
                self.0
            }
        }
    };
}

quantity!(Voltage, |_: f64| true);
quantity!(Current, |_: f64| true);
quantity!(Resistance, |v: f64| v > 0.0);
quantity!(Conductance, |v: f64| v > 0.0);
quantity!(Power, |_: f64| true);
quantity!(Energy, |_: f64| true);
quantity!(AbsoluteTemperature, |v: f64| v >= 0.0);
quantity!(TemperatureDelta, |_: f64| true);
quantity!(HeatCapacity, |v: f64| v > 0.0);
quantity!(ThermalConductance, |v: f64| v >= 0.0);
quantity!(Duration, |v: f64| v > 0.0);
quantity!(SimulationTime, |v: f64| v >= 0.0);

impl Voltage {
    pub fn power_at(self, current: Current) -> Result<Power, QuantityError> {
        Power::new(self.get() * current.get())
    }
}

impl Resistance {
    pub fn conductance(self) -> Result<Conductance, QuantityError> {
        Conductance::new(self.get().recip())
    }
}

impl Power {
    pub fn energy_over(self, duration: Duration) -> Result<Energy, QuantityError> {
        Energy::new(self.get() * duration.get())
    }
}

impl AbsoluteTemperature {
    pub fn difference(self, other: Self) -> Result<TemperatureDelta, QuantityError> {
        TemperatureDelta::new(self.get() - other.get())
    }

    pub fn shifted(self, delta: TemperatureDelta) -> Result<Self, QuantityError> {
        Self::new(self.get() + delta.get())
    }
}

impl HeatCapacity {
    pub fn thermal_energy(self, temperature: AbsoluteTemperature) -> Result<Energy, QuantityError> {
        Energy::new(self.get() * temperature.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_nonfinite_and_invalid_domains() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(Energy::new(value), Err(QuantityError::NonFinite));
        }
        assert_eq!(Resistance::new(0.0), Err(QuantityError::OutOfDomain));
        assert_eq!(HeatCapacity::new(-1.0), Err(QuantityError::OutOfDomain));
        assert_eq!(AbsoluteTemperature::new(-1.0), Err(QuantityError::OutOfDomain));
        assert_eq!(Duration::new(0.0), Err(QuantityError::OutOfDomain));
        assert_eq!(Energy::new(-0.0).unwrap().get().to_bits(), 0);
    }

    #[test]
    fn typed_operations_and_overflow() {
        let p = Voltage::new(12.0).unwrap().power_at(Current::new(2.0).unwrap()).unwrap();
        assert_eq!(p.get(), 24.0);
        assert_eq!(p.energy_over(Duration::new(10.0).unwrap()).unwrap().get(), 240.0);
        assert_eq!(Resistance::new(5.0).unwrap().conductance().unwrap().get(), 0.2);
        let t = AbsoluteTemperature::new(300.0).unwrap();
        let other = AbsoluteTemperature::new(280.0).unwrap();
        assert_eq!(t.difference(other).unwrap().get(), 20.0);
        assert_eq!(other.shifted(t.difference(other).unwrap()).unwrap(), t);
        assert_eq!(HeatCapacity::new(100.0).unwrap().thermal_energy(t).unwrap().get(), 30000.0);
        assert_eq!(
            Power::new(f64::MAX).unwrap().energy_over(Duration::new(2.0).unwrap()),
            Err(QuantityError::NonFinite)
        );
    }
}
