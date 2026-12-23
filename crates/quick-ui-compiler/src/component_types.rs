//! Marker types used by the Rust component definition structs in
//! [`components`](crate::components). They exist so the component schema is
//! real, compile-checked Rust with doc comments.

pub struct Identifier;
pub struct Text;
pub struct Bool;
pub struct Float;
pub struct PositiveInt;
pub struct Index;
pub struct IndexList;
pub struct Options;
pub struct MenuName;
pub struct InputStyle;
pub struct TimeOfDay;
pub struct DateIso;
pub struct ColorHex;
pub struct UnitText;
pub struct DigitText;
