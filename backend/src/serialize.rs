use crate::models::r#type::ServerSoftware;
use jiff::{Timestamp, civil::DateTime, fmt::temporal::DateTimePrinter};
use serde::Serializer;

fn printer(subsec_nanosecond: i32) -> DateTimePrinter {
    let precision = if subsec_nanosecond == 0 {
        0
    } else if subsec_nanosecond % 1_000_000 == 0 {
        3
    } else if subsec_nanosecond % 1_000 == 0 {
        6
    } else {
        9
    };

    DateTimePrinter::new().precision(Some(precision))
}

pub fn datetime<S: Serializer>(value: &DateTime, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&printer(value.subsec_nanosecond()).datetime_to_string(value))
}

pub fn timestamp<S: Serializer>(value: &Timestamp, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&printer(value.subsec_nanosecond()).timestamp_to_string(value))
}

pub fn datetime_option<S: Serializer>(
    value: &Option<DateTime>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => datetime(value, serializer),
        None => serializer.serialize_none(),
    }
}

pub fn timestamp_option<S: Serializer>(
    value: &Option<Timestamp>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => timestamp(value, serializer),
        None => serializer.serialize_none(),
    }
}

pub fn type_names<S: Serializer>(
    value: &[ServerSoftware],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(value.iter().map(|software| software.type_name()))
}
