use std::fmt::{Display, Formatter};

#[derive(Debug)]
#[non_exhaustive]
pub enum MalDataType {
    List(Vec<Self>),
    Integer(i32),
    Symbol(String),
}

impl Display for MalDataType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::List(v) => {
                write!(f, "(")?;
                for (i, data) in v.iter().enumerate() {
                    if i != 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{data}")?; // recursively calls itself!
                }
                write!(f, ")")?;
                Ok(())
            }
            Self::Integer(i) => write!(f, "{i}"),
            Self::Symbol(s) => write!(f, "{s}"),
        }
    }
}

