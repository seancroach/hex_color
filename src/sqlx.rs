//! Stores a [`HexColor`] in a 32-bit integer column, on any `sqlx` database.
//!
//! The bounds defer to the database's own support for `i32`, so no driver is
//! named here or enabled by this crate.

use sqlx::encode::IsNull;
use sqlx::error::BoxDynError;
use sqlx::{Database, Decode, Encode, Type};

use crate::HexColor;

#[cfg_attr(doc_cfg, doc(cfg(feature = "sqlx")))]
impl<DB> Type<DB> for HexColor
where
    DB: Database,
    i32: Type<DB>,
{
    fn type_info() -> DB::TypeInfo {
        <i32 as Type<DB>>::type_info()
    }

    fn compatible(ty: &DB::TypeInfo) -> bool {
        <i32 as Type<DB>>::compatible(ty)
    }
}

#[cfg_attr(doc_cfg, doc(cfg(feature = "sqlx")))]
impl<'q, DB> Encode<'q, DB> for HexColor
where
    DB: Database,
    i32: Encode<'q, DB>,
{
    /// Encodes the bits of [`HexColor::to_u32`] as an `i32`, which is negative
    /// if the red component is `0x80` or more.
    fn encode_by_ref(&self, buf: &mut DB::ArgumentBuffer) -> Result<IsNull, BoxDynError> {
        i32::from_be_bytes(self.to_be_bytes()).encode(buf)
    }
}

#[cfg_attr(doc_cfg, doc(cfg(feature = "sqlx")))]
impl<'r, DB> Decode<'r, DB> for HexColor
where
    DB: Database,
    i32: Decode<'r, DB>,
{
    /// Decodes the bits of an `i32` as [`HexColor::from_u32`] does. Every value
    /// is a color.
    fn decode(value: DB::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let [r, g, b, a] = i32::decode(value)?.to_be_bytes();
        Ok(HexColor::rgba(r, g, b, a))
    }
}
