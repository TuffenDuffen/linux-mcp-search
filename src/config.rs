use anyhow::anyhow;

use crate::embedders::{Embedder, FakeEmbedder};

pub struct Config {
    pub embedder: String,
    pub pg_opts: PostgresOptions,
}

pub struct PostgresOptions {
    pub domain: String,
    pub port: String,
    pub database: String,
    pub user: String,
    pub password: String,
}

pub fn fake_config() -> Config {
    Config {
        embedder: "FakeEmbedder".into(),
        pg_opts: PostgresOptions {
            domain: "localhost".into(),
            port: "5432".into(),
            database: "postgres".into(),
            user: "postgres".into(),
            password: "password".into(),
        },
    }
}

pub fn pick_embedder(name: String) -> anyhow::Result<Embedder> {
    match name.as_str() {
        "FakeEmbedder" => Ok(Embedder::FakeEmbedder(FakeEmbedder { normalizing: true })),
        _ => Err(anyhow!("No recognized embedder!")),
    }
}
