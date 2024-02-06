use std::collections::HashMap;

use ordered_float::NotNan;
use phf::phf_set;

pub mod lexing;
pub mod parsing;

#[derive(Debug, PartialEq, Eq, Hash)]
enum HashTypes {
    Boolean(bool),
    /// None = Nan and Some = non NaN value.
    Number(Option<NotNan<f64>>),
    String(String),
}

#[derive(Debug, PartialEq, Eq)]
enum Type {
    Boolean(bool),
    Number(NotNan<f64>),
    String(String),
    HashTable(HashMap<HashTypes, Type>),
    // Test if reference of Type is a better index.
    // Look into BTreeMap
    //IndexTable(Vec<Type>), TODO special case. Could be used for more perf
    // TODO Function
}

// TODO support nan
type LuaType = Option<Type>;

