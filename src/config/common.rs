use serde::{Deserialize, Deserializer, de::Visitor};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Glob(glob::Pattern);

impl<'de> Deserialize<'de> for Glob {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GlobVisitor;
        impl Visitor<'_> for GlobVisitor {
            type Value = Glob;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a valid unix-style path pattern (glob)")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                glob::Pattern::new(v).map_err(E::custom).map(Glob)
            }
        }

        deserializer.deserialize_str(GlobVisitor)
    }
}

impl Glob {
    pub fn matches(&self, other: &str) -> bool {
        if other.starts_with('/') {
            self.0.matches_with(
                other,
                glob::MatchOptions {
                    case_sensitive: true,
                    require_literal_separator: true,
                    require_literal_leading_dot: false,
                },
            )
        } else {
            self.0.matches_with(
                &format!("/{other}"),
                glob::MatchOptions {
                    case_sensitive: true,
                    require_literal_separator: true,
                    require_literal_leading_dot: false,
                },
            )
        }
    }
}

impl TryFrom<&'_ str> for Glob {
    type Error = glob::PatternError;
    fn try_from(value: &'_ str) -> Result<Self, glob::PatternError> {
        Ok(Self(glob::Pattern::new(value)?))
    }
}
