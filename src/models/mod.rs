mod prelude {
    pub use schemars::JsonSchema;
    pub use serde::{Deserialize, Serialize};
    pub use std::{fmt, ops::Deref, str::FromStr};
}

pub mod color;
pub mod ohlcvt;
pub mod line;
