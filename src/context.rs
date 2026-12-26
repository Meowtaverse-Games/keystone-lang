use crate::ast::{Expr, Type};
use crate::error::{Error, OutOfScopeReason};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct TypeContext {
    pub vars: HashMap<String, Type>,
    pub(crate) hidden: HashMap<String, OutOfScopeReason>,
    pub(crate) hidden_here: HashSet<String>,
}

impl TypeContext {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
            hidden: HashMap::new(),
            hidden_here: HashSet::new(),
        }
    }

    pub(crate) fn branch(&self) -> TypeContext {
        let mut branch = self.clone();
        branch.hidden_here.clear();
        branch
    }

    pub(crate) fn hidden_here(&self, name: &str) -> Option<&OutOfScopeReason> {
        self.hidden_here
            .contains(name)
            .then(|| self.hidden.get(name))
            .flatten()
    }

    fn hide(&mut self, name: &str, reason: OutOfScopeReason) {
        self.hidden.insert(name.to_owned(), reason);
        self.hidden_here.insert(name.to_owned());
    }

    pub fn set(&mut self, name: &str, typ: Type) {
        self.hidden.remove(name);
        self.hidden_here.remove(name);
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
        for name in &inner.hidden_here {
            if let Some(why) = inner.hidden.get(name)
                && !self.vars.contains_key(name)
            {
                self.hide(name, why.clone());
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
                self.hide(name, reason(name));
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
