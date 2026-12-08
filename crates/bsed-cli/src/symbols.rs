use anyhow::{Context, Result, ensure};
use bsed_lang::relocation::{
    RelocationIntent, RelocationRequest, RelocationResolver, RelocationResolverIdentity,
    ResolvedRelocation,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use crate::args::number;

#[derive(Default)]
pub struct Symbols(BTreeMap<(RelocationIntent, String), (u64, String)>);

impl Symbols {
    pub fn parse(values: &[String]) -> Result<Self> {
        let mut symbols = Self::default();
        for definition in values {
            let (key, address) = definition
                .rsplit_once('=')
                .context("expected namespace:symbol=address")?;
            let (namespace, name) = key
                .split_once(':')
                .context("expected namespace:symbol=address")?;
            let intent = RelocationIntent::from_namespace(namespace)?;
            ensure!(!name.is_empty(), "symbol name is empty");
            ensure!(
                !intent.is_object(),
                "object-record relocations require a format cartridge"
            );
            let address = number(address).map_err(anyhow::Error::msg)?;
            let digest = hex::encode(Sha256::digest(definition.as_bytes()));
            ensure!(
                symbols
                    .0
                    .insert((intent, name.into()), (address, digest))
                    .is_none(),
                "duplicate symbol '{key}'"
            );
        }
        Ok(symbols)
    }

    /// Merge read-only fallback symbols discovered from the input binary; explicit
    /// `--symbol` definitions take precedence.
    pub fn with_fallback(
        mut self,
        fallback: BTreeMap<(RelocationIntent, String), (u64, String)>,
    ) -> Self {
        for (key, value) in fallback {
            self.0.entry(key).or_insert(value);
        }
        self
    }
}

impl RelocationResolver for Symbols {
    fn identity(&self) -> RelocationResolverIdentity {
        RelocationResolverIdentity {
            id: "bsed.argv".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        }
    }

    fn resolve(&self, request: &RelocationRequest) -> Result<ResolvedRelocation, String> {
        let expression = &request.expression;
        let (address, digest) = self
            .0
            .get(&(expression.intent, expression.symbol.clone()))
            .ok_or_else(|| {
                format!(
                    "supply --symbol '{}:{}=ADDRESS'",
                    expression.intent.namespace(),
                    expression.symbol
                )
            })?;
        Ok(ResolvedRelocation {
            resolver: self.identity(),
            target: *address,
            evidence_sha256: digest.clone(),
            object_record: None,
        })
    }
}
