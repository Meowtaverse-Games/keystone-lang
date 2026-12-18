use crate::ast::{Expr, Type};
use crate::error::{Error, OutOfScopeReason};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TypeContext {
    pub vars: HashMap<String, Type>,
    pub(crate) hidden: HashMap<String, OutOfScopeReason>,
}

impl TypeContext {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
            hidden: HashMap::new(),
        }
    }

    pub fn set(&mut self, name: &str, typ: Type) {
        self.hidden.remove(name);
        self.vars.insert(name.to_string(), typ);
    }

    pub(crate) fn missing(&self, name: &str) -> Error {
        match self.hidden.get(name) {
            Some(reason) => Error::OutOfScope {
                name: name.to_owned(),
                reason: reason.clone(),
            },
            None => Error::NameError {
                name: name.to_owned(),
            },
        }
    }

    pub(crate) fn keep_hidden(&mut self, inner: &TypeContext) {
        for (name, why) in &inner.hidden {
            if !self.vars.contains_key(name) {
                self.hidden.insert(name.clone(), why.clone());
            }
        }
    }

    pub(crate) fn hide_set_in(
        &mut self,
        inner: &TypeContext,
        reason: impl Fn(&str) -> OutOfScopeReason,
    ) {
        for name in inner.vars.keys() {
            if !self.vars.contains_key(name) {
                self.hidden.insert(name.clone(), reason(name));
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&Type> {
        self.vars.get(name)
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeContext {
    pub vars: HashMap<String, Expr>,
}

impl RuntimeContext {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
        }
    }

    pub fn set(&mut self, name: &str, expr: Expr) {
        self.vars.insert(name.to_string(), expr);
    }

    /// The type checker should make this unreachable; report it rather than panic if not.
    pub fn get(&self, name: &str) -> Result<&Expr, Error> {
        self.vars.get(name).ok_or_else(|| Error::NameError {
            name: name.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_an_unset_runtime_variable_is_an_error() {
        assert_eq!(
            RuntimeContext::new().get("y"),
            Err(Error::NameError {
                name: "y".to_string()
            })
        );
    }
}
