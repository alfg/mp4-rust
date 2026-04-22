use crate::mp4box::BoxType;
use std::fmt;

#[derive(Debug)]
pub enum Error {
    IoError(std::io::Error),
    InvalidData(&'static str),
    BoxNotFound(BoxType),
    Box2NotFound(BoxType, BoxType),
    TrakNotFound(u32),
    BoxInTrakNotFound(u32, BoxType),
    BoxInTrafNotFound(u32, BoxType),
    BoxInStblNotFound(u32, BoxType),
    EntryInStblNotFound(u32, BoxType, u32),
    EntryInTrunNotFound(u32, BoxType, u32),
    UnsupportedBoxVersion(BoxType, u8),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::IoError(e) => write!(f, "{}", e),
            Error::InvalidData(s) => write!(f, "{}", s),
            Error::BoxNotFound(t) => write!(f, "{} not found", t),
            Error::Box2NotFound(t1, t2) => write!(f, "{} and {} not found", t1, t2),
            Error::TrakNotFound(id) => write!(f, "trak[{}] not found", id),
            Error::BoxInTrakNotFound(id, t) => write!(f, "trak[{}].{} not found", id, t),
            Error::BoxInTrafNotFound(id, t) => write!(f, "traf[{}].{} not found", id, t),
            Error::BoxInStblNotFound(id, t) => write!(f, "trak[{}].stbl.{} not found", id, t),
            Error::EntryInStblNotFound(id, t, entry) => {
                write!(f, "trak[{}].stbl.{}.entry[{}] not found", id, t, entry)
            }
            Error::EntryInTrunNotFound(id, t, entry) => {
                write!(f, "traf[{}].trun.{}.entry[{}] not found", id, t, entry)
            }
            Error::UnsupportedBoxVersion(t, v) => {
                write!(f, "{} version {} is not supported", t, v)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::IoError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::IoError(err)
    }
}
