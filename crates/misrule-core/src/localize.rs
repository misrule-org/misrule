// Copyright (c) 2026 Victoria B. Sagady
// spdx-license-identifier: AGPL-3.0-only

//! This module provides a [`Localize`] trait which provides a simple interface
//! for transporting [`Localizable`] structs with an identifier and arguments
//! which are then passed into a localization catalogue.

/// Holds id and arguments for i18n localization
#[derive(Debug, Clone, PartialEq)]
pub struct Localizable {
    id: &'static str,
    arguments: Vec<(&'static str, Argument)>,
}

impl Localizable {
    /// Returns [`Localizable`] with message id for i18n localization catalogue.
    ///
    /// # Example
    ///
    /// ```
    /// use misrule_core::localize::Localizable;
    ///
    /// let message = Localizable::new("my-message-id");
    ///
    /// assert_eq!(message.id(), "my-message-id");
    /// ```
    /// `
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            arguments: Vec::new(),
        }
    }

    /// Append an [`Argument`] to a [`Localizable`]
    ///
    /// Useful for chaining arguments on creation.
    ///
    /// # Example
    ///
    /// ```
    /// use misrule_core::localize::{Localizable, Argument};
    ///
    /// let message = Localizable::new("my-message-id").with("arg-name",45);
    /// assert_eq!(message.arguments()[0].0, "arg-name");
    /// assert_eq!(message.arguments()[0].1, Argument::Integer(45));
    /// ```
    pub fn with(mut self, name: &'static str, value: impl Into<Argument>) -> Self {
        self.arguments.push((name, value.into()));
        self
    }

    /// The Id used to look up the translation.
    pub fn id(&self) -> &'static str {
        self.id
    }

    /// The named values for the translation.
    pub fn arguments(&self) -> &[(&'static str, Argument)] {
        &self.arguments
    }
}

/// Provides localization support for error codes.
pub trait Localize: std::fmt::Display {
    /// The message Id and the values its translations can use.
    fn message(&self) -> Localizable;
}

/// Argument used to insert into translation.
#[derive(Debug, PartialEq, Clone)]
pub enum Argument {
    /// A text argument like "name"
    Text(String),
    /// A number
    Integer(i64),
    /// A float
    Float(f64),
}

impl From<&str> for Argument {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Argument {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<i64> for Argument {
    fn from(num: i64) -> Self {
        Self::Integer(num)
    }
}

impl From<f64> for Argument {
    fn from(num: f64) -> Self {
        Self::Float(num)
    }
}

impl From<f32> for Argument {
    fn from(num: f32) -> Self {
        if !num.is_finite() || num == 0.0 {
            return Self::Float(num as f64);
        }

        // Round to 7 digits to eliminate floating point precision noise.
        // As this is for localization and feedback, the values beyond
        // 6 should not be meaningful, but we can re-address later.
        let magnitude = num.abs().log10().floor() as i32;
        let scale = 10_f64.powi(6 - magnitude);
        Self::Float(((num as f64) * scale).round() / scale)
    }
}

macro_rules! impl_from_ints {
    ($($source:ty),+) => {
        $(
            impl From<$source> for Argument {
                fn from(val: $source) -> Self {
                    Self::Integer(i64::try_from(val).unwrap_or(i64::MAX))
                }
            }
        )+
    };
}

impl_from_ints!(u8, u16, u32, u64, u128, i8, i16, i32, i128, usize);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argument_from_ints() {
        assert_eq!(Argument::from(8_u8), Argument::Integer(8));
        assert_eq!(Argument::from(16_u16), Argument::Integer(16));
        assert_eq!(Argument::from(32_u32), Argument::Integer(32));
        assert_eq!(Argument::from(64_u64), Argument::Integer(64));
        assert_eq!(Argument::from(128_u128), Argument::Integer(128));
        assert_eq!(Argument::from(-8_i8), Argument::Integer(-8));
        assert_eq!(Argument::from(-16_i16), Argument::Integer(-16));
        assert_eq!(Argument::from(-32_i32), Argument::Integer(-32));
        assert_eq!(Argument::from(-64_i64), Argument::Integer(-64));
        assert_eq!(Argument::from(-128_i128), Argument::Integer(-128));
    }

    #[test]
    fn argument_from_float() {
        assert_eq!(Argument::from(1.000005_f32), Argument::Float(1.000005));
        assert_eq!(Argument::from(-30.035_f64), Argument::Float(-30.035));
    }

    #[test]
    fn argument_from_ints_returns_max_on_fail() {
        assert_eq!(Argument::from(u64::MAX), Argument::Integer(i64::MAX));
        assert_eq!(Argument::from(i128::MIN), Argument::Integer(i64::MAX));
    }
}
