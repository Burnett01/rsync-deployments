use crate::{Result, input};
use std::{fmt, str::FromStr};

pub(super) enum LogLevel {
    Quiet,
    Fatal,
    Error,
    Info,
    Verbose,
    Debug,
    Debug1,
    Debug2,
    Debug3,
}

impl LogLevel {
    pub(super) fn from_inputs() -> Result<Self> {
        if input("DEBUG")? == "true" {
            return Ok(Self::Debug);
        }

        Ok(input("LOG_LEVEL")?.parse()?)
    }
}

impl FromStr for LogLevel {
    type Err = &'static str;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.to_ascii_uppercase().as_str() {
            "QUIET" => Ok(Self::Quiet),
            "FATAL" => Ok(Self::Fatal),
            "" | "ERROR" => Ok(Self::Error),
            "INFO" => Ok(Self::Info),
            "VERBOSE" => Ok(Self::Verbose),
            "DEBUG" => Ok(Self::Debug),
            "DEBUG1" => Ok(Self::Debug1),
            "DEBUG2" => Ok(Self::Debug2),
            "DEBUG3" => Ok(Self::Debug3),
            _ => Err("invalid log_level"),
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Quiet => "QUIET",
            Self::Fatal => "FATAL",
            Self::Error => "ERROR",
            Self::Info => "INFO",
            Self::Verbose => "VERBOSE",
            Self::Debug => "DEBUG",
            Self::Debug1 => "DEBUG1",
            Self::Debug2 => "DEBUG2",
            Self::Debug3 => "DEBUG3",
        })
    }
}
