use num_bigint::BigUint;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
/// All counts and concrete offsets cross IPC as decimal strings, including small counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct BigCount(pub BigUint);
impl BigCount {
    pub fn zero() -> Self {
        Self::default()
    }
    pub fn one() -> Self {
        Self(1u32.into())
    }
    pub fn from_usize(n: usize) -> Self {
        Self(n.into())
    }
    pub fn decimal(&self) -> String {
        self.0.to_string()
    }
    pub fn is_zero(&self) -> bool {
        self.0 == BigUint::default()
    }
    pub(crate) fn add(&mut self, n: &Self) {
        self.0 += &n.0;
    }
    pub(crate) fn product(&self, n: &Self) -> Self {
        Self(&self.0 * &n.0)
    }
    pub(crate) fn subtract(&mut self, n: &Self) -> super::Result<()> {
        if self.0 < n.0 {
            return Err(super::error(
                "INDEX_INVARIANT",
                "Overlapping partitions or invalid count subtraction",
            ));
        }
        self.0 -= &n.0;
        Ok(())
    }
    pub(crate) fn div_rem(&self, n: &Self) -> (Self, Self) {
        (Self(&self.0 / &n.0), Self(&self.0 % &n.0))
    }
}
impl Serialize for BigCount {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.decimal())
    }
}
impl<'de> Deserialize<'de> for BigCount {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        if text.is_empty() || !text.bytes().all(|c| c.is_ascii_digit()) {
            return Err(serde::de::Error::custom(
                "Expected an unsigned decimal string",
            ));
        }
        text.parse::<BigUint>()
            .map(Self)
            .map_err(serde::de::Error::custom)
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CountStatus {
    Exact,
    Pending,
    NotCertified,
    Incomplete,
}
#[derive(Debug, Clone, Serialize)]
pub struct CertifiedCount {
    pub status: CountStatus,
    pub value: Option<BigCount>,
}
impl CertifiedCount {
    pub fn exact(n: BigCount) -> Self {
        Self {
            status: CountStatus::Exact,
            value: Some(n),
        }
    }
    pub fn pending() -> Self {
        Self {
            status: CountStatus::Pending,
            value: None,
        }
    }
    pub fn uncertified() -> Self {
        Self {
            status: CountStatus::NotCertified,
            value: None,
        }
    }
}
