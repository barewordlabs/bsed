//! Structured, bounded statements in a retained host expression.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProgramStatement<E> {
    Bind {
        name: String,
        value: E,
    },
    Assign {
        name: String,
        value: E,
    },
    If {
        condition: E,
        then_body: Vec<Self>,
        else_body: Vec<Self>,
    },
    For {
        index: String,
        start: E,
        end: E,
        maximum: u16,
        item: Option<ProgramItem<E>>,
        body: Vec<Self>,
    },
    Break,
    Continue,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(bound(deserialize = "E: Deserialize<'de>"))]
pub struct ProgramItem<E> {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<E>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prepare: Vec<ProgramStatement<E>>,
    pub value: E,
}

impl<E> ProgramStatement<E> {
    /// A pipeline guard admits the remainder of the iteration on success.
    pub fn iteration_guard(&self) -> Option<&E> {
        match self {
            Self::If {
                condition,
                then_body,
                else_body,
            } if then_body.is_empty() && matches!(else_body.as_slice(), [Self::Continue]) => {
                Some(condition)
            }
            _ => None,
        }
    }
}

impl<E> ProgramStatement<E> {
    pub fn visit_expressions_mut(&mut self, visit: &mut impl FnMut(&mut E)) {
        match self {
            Self::Bind { value, .. } | Self::Assign { value, .. } => visit(value),
            Self::If {
                condition,
                then_body,
                else_body,
            } => {
                visit(condition);
                for statement in then_body.iter_mut().chain(else_body) {
                    statement.visit_expressions_mut(visit);
                }
            }
            Self::For {
                start,
                end,
                item,
                body,
                ..
            } => {
                visit(start);
                visit(end);
                if let Some(item) = item {
                    if let Some(filter) = &mut item.filter {
                        visit(filter);
                    }
                    for stage in &mut item.prepare {
                        stage.visit_expressions_mut(visit);
                    }
                    visit(&mut item.value);
                }
                for statement in body {
                    statement.visit_expressions_mut(visit);
                }
            }
            Self::Break | Self::Continue => {}
        }
    }

    pub fn map_expression<T>(self, map: &mut impl FnMut(E) -> T) -> ProgramStatement<T> {
        self.try_map(&mut |value| Ok::<_, std::convert::Infallible>(map(value)))
            .unwrap_or_else(|error| match error {})
    }

    pub(super) fn try_map<T, Error>(
        self,
        map: &mut impl FnMut(E) -> Result<T, Error>,
    ) -> Result<ProgramStatement<T>, Error> {
        use ProgramStatement::*;
        Ok(match self {
            Bind { name, value } => Bind {
                name,
                value: map(value)?,
            },
            Assign { name, value } => Assign {
                name,
                value: map(value)?,
            },
            If {
                condition,
                then_body,
                else_body,
            } => If {
                condition: map(condition)?,
                then_body: map_body(then_body, map)?,
                else_body: map_body(else_body, map)?,
            },
            For {
                index,
                start,
                end,
                maximum,
                item,
                body,
            } => For {
                index,
                start: map(start)?,
                end: map(end)?,
                maximum,
                item: item
                    .map(|item| {
                        Ok::<_, Error>(ProgramItem {
                            name: item.name,
                            filter: item.filter.map(&mut *map).transpose()?,
                            prepare: map_body(item.prepare, map)?,
                            value: map(item.value)?,
                        })
                    })
                    .transpose()?,
                body: map_body(body, map)?,
            },
            Break => Break,
            Continue => Continue,
        })
    }

    pub(super) fn any_expression(&self, predicate: &mut impl FnMut(&E) -> bool) -> bool {
        match self {
            Self::Bind { value, .. } | Self::Assign { value, .. } => predicate(value),
            Self::If {
                condition,
                then_body,
                else_body,
            } => {
                predicate(condition)
                    || then_body
                        .iter()
                        .chain(else_body)
                        .any(|s| s.any_expression(predicate))
            }
            Self::For {
                start,
                end,
                item,
                body,
                ..
            } => {
                predicate(start)
                    || predicate(end)
                    || item.as_ref().is_some_and(|item| {
                        item.filter.as_ref().is_some_and(&mut *predicate)
                            || item
                                .prepare
                                .iter()
                                .any(|step| step.any_expression(predicate))
                            || predicate(&item.value)
                    })
                    || body.iter().any(|s| s.any_expression(predicate))
            }
            Self::Break | Self::Continue => false,
        }
    }
}

fn map_body<E, T, Error>(
    body: Vec<ProgramStatement<E>>,
    map: &mut impl FnMut(E) -> Result<T, Error>,
) -> Result<Vec<ProgramStatement<T>>, Error> {
    body.into_iter()
        .map(|statement| statement.try_map(map))
        .collect()
}
