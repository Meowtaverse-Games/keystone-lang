use crate::ast::{Callee, Expr, Op, Statement, Type};
use crate::context::TypeContext;
use crate::error::*;

fn differing_type(set: &Type, hidden: Option<&OutOfScopeReason>) -> Option<Type> {
    match hidden {
        Some(OutOfScopeReason::DifferentTypes {
            then_type,
            else_type,
        }) => Some(
            if then_type != set {
                then_type
            } else {
                else_type
            }
            .clone(),
        ),
        _ => None,
    }
}

fn check_body(body: &[Statement], ctx: &mut TypeContext, block: Block) -> Result<(), Error> {
    let mut inner = ctx.clone();
    check(body, &mut inner)?;
    ctx.keep_hidden(&inner);
    ctx.hide_set_in(&inner, |_| OutOfScopeReason::SetInside(block));
    Ok(())
}

pub fn expr_check(input: &Expr, ctx: &mut TypeContext) -> Result<Type, Error> {
    match input {
        Expr::String(_) => Ok(Type::String),
        Expr::Uint(_) => Ok(Type::Uint),
        Expr::Float(_) => Ok(Type::Float),
        Expr::Boolean(_) => Ok(Type::Boolean),
        Expr::Direction(_) => Ok(Type::Direction),
        Expr::Var(s) => ctx.get(s).cloned().ok_or_else(|| ctx.missing(s)),
        Expr::Call { callee, args } => {
            let len = args.len() as u8;
            match (callee, len) {
                (Callee::IsTouched, 0) => Ok(Type::Boolean),
                (Callee::IsTouched, _) => Err(Error::ArgError {
                    called: String::from("is_touched()"),
                    expected: 0,
                    got: len,
                }),
                (Callee::IsEmpty, 1) => {
                    ensure_type(expr_check(&args[0], ctx)?, Type::Direction, "is_empty()")?;
                    Ok(Type::Boolean)
                }
                (Callee::IsEmpty, _) => Err(Error::ArgError {
                    called: String::from("is_empty()"),
                    expected: 1,
                    got: len,
                }),
                (Callee::Rand, 0) => Ok(Type::Float),
                (Callee::Rand, 1) => {
                    ensure_type(expr_check(&args[0], ctx)?, Type::Uint, "rand()")?;
                    Ok(Type::Uint)
                }
                (Callee::Rand, 2) => {
                    ensure_type(expr_check(&args[0], ctx)?, Type::Uint, "rand()")?;
                    ensure_type(expr_check(&args[1], ctx)?, Type::Uint, "rand()")?;
                    Ok(Type::Uint)
                }
                (Callee::Rand, _) => Err(Error::ArgError {
                    called: String::from("rand()"),
                    expected: 2,
                    got: len,
                }),
            }
        }
        Expr::Unary { op, exp } => {
            let typ = expr_check(exp, ctx)?;
            if let Type::Boolean = typ {
                Ok(Type::Boolean)
            } else {
                Err(Error::InvalidUnaryOperandType {
                    op: op.clone(),
                    typ,
                })
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let left = expr_check(lhs, ctx)?;
            let right = expr_check(rhs, ctx)?;
            if left != right {
                return Err(Error::MismatchedTypes {
                    op: op.clone(),
                    left,
                    right,
                });
            }
            match (left, op) {
                (Type::Uint, Op::Add | Op::Sub | Op::Mul | Op::Div) => Ok(Type::Uint),
                (Type::Uint, Op::Eq | Op::Neq | Op::Ge | Op::Le | Op::Gt | Op::Lt) => {
                    Ok(Type::Boolean)
                }
                (Type::Float, Op::Add | Op::Sub | Op::Mul | Op::Div) => Ok(Type::Float),
                (Type::Float, Op::Eq | Op::Neq | Op::Ge | Op::Le | Op::Gt | Op::Lt) => {
                    Ok(Type::Boolean)
                }
                (Type::String, Op::Add) => Ok(Type::String),
                (Type::String, Op::Eq | Op::Neq) => Ok(Type::Boolean),
                (Type::Boolean, Op::And | Op::Or) => Ok(Type::Boolean),
                (Type::Boolean, Op::Eq | Op::Neq) => Ok(Type::Boolean),
                (Type::Direction, Op::Eq | Op::Neq) => Ok(Type::Boolean),
                (typ, _) => Err(Error::InvalidOperandType {
                    op: op.clone(),
                    typ,
                }),
            }
        }
    }
}

fn ensure_type(actual: Type, expected: Type, name: &str) -> Result<(), Error> {
    if actual == expected {
        Ok(())
    } else {
        Err(Error::UnexpectedType {
            statement: String::from(name),
            found_type: actual,
        })
    }
}
fn ensure_types(actual: Type, expected_list: &[Type], name: &str) -> Result<(), Error> {
    if expected_list.contains(&actual) {
        Ok(())
    } else {
        Err(Error::UnexpectedType {
            statement: String::from(name),
            found_type: actual,
        })
    }
}

pub fn check(input: &[Statement], ctx: &mut TypeContext) -> Result<(), Error> {
    for i in input {
        match i {
            Statement::Print(x) => {
                expr_check(x, ctx)?;
            }
            Statement::Move(x) => ensure_type(expr_check(x, ctx)?, Type::Direction, "Move")?,
            Statement::Turn(x) => ensure_type(expr_check(x, ctx)?, Type::Direction, "Turn")?,
            Statement::Dig(x) => ensure_type(expr_check(x, ctx)?, Type::Direction, "Dig")?,
            Statement::Place(x) => ensure_type(expr_check(x, ctx)?, Type::Direction, "Place")?,
            Statement::Sleep(x) => {
                ensure_types(expr_check(x, ctx)?, &[Type::Float, Type::Uint], "Sleep")?
            }
            Statement::Let(s, x) => {
                let t = expr_check(x, ctx)?;
                if let Some(from) = ctx.get(s)
                    && *from != t
                {
                    return Err(Error::TypeChanged {
                        name: s.to_owned(),
                        from: from.clone(),
                        to: t,
                    });
                }
                ctx.set(s, t);
            }
            // A body may run zero times, so variables it introduces stay inside it.
            Statement::Loop(x, y) => {
                ensure_type(expr_check(x, ctx)?, Type::Uint, "Loop")?;
                check_body(y, ctx, Block::Loop)?;
            }
            Statement::While(x, y) => {
                ensure_type(expr_check(x, ctx)?, Type::Boolean, "While")?;
                check_body(y, ctx, Block::While)?;
            }
            Statement::If(x, y, None) => {
                ensure_type(expr_check(x, ctx)?, Type::Boolean, "If")?;
                check_body(y, ctx, Block::If)?;
            }
            Statement::If(x, y, Some(z)) => {
                ensure_type(expr_check(x, ctx)?, Type::Boolean, "If")?;
                let mut then_ctx = ctx.clone();
                let mut else_ctx = ctx.clone();
                check(y, &mut then_ctx)?;
                check(z, &mut else_ctx)?;
                // Only variables set with the same type in both branches stay.
                for (name, typ) in &then_ctx.vars {
                    if else_ctx.get(name) == Some(typ) {
                        ctx.set(name, typ.clone());
                    }
                }
                let reason = |name: &str| {
                    let (then_type, else_type) = match (then_ctx.get(name), else_ctx.get(name)) {
                        (Some(then_type), Some(else_type)) => {
                            (then_type.clone(), else_type.clone())
                        }
                        (Some(then_type), None) => {
                            match differing_type(then_type, else_ctx.hidden.get(name)) {
                                Some(else_type) => (then_type.clone(), else_type),
                                None => return OutOfScopeReason::SetInSomeBranches,
                            }
                        }
                        (None, Some(else_type)) => {
                            match differing_type(else_type, then_ctx.hidden.get(name)) {
                                Some(then_type) => (then_type, else_type.clone()),
                                None => return OutOfScopeReason::SetInSomeBranches,
                            }
                        }
                        (None, None) => return OutOfScopeReason::SetInSomeBranches,
                    };
                    OutOfScopeReason::DifferentTypes {
                        then_type,
                        else_type,
                    }
                };
                ctx.keep_hidden(&then_ctx);
                ctx.keep_hidden(&else_ctx);
                ctx.hide_set_in(&then_ctx, reason);
                ctx.hide_set_in(&else_ctx, reason);
            }
            Statement::Send(x) => {
                ensure_types(expr_check(x, ctx)?, &[Type::Uint, Type::String], "Send")?
            }
            Statement::Receive(x) => {
                ensure_types(expr_check(x, ctx)?, &[Type::Uint, Type::String], "Receive")?
            }
        }
    }
    Ok(())
}
