use anyhow::Error;
use rmcp::{
    ErrorData, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
};
use sqlx::{Pool, Postgres, Row, postgres::PgPoolOptions};
use std::sync::Arc;
use std::time::Instant;
use tokio::io::{stdin, stdout};

use crate::{
    config::{Config, fake_config, pick_embedder},
    embedders::Embedder,
};

mod config;
mod embedders;

struct Runtime {
    embedder: Embedder,
    pool: Pool<Postgres>,
}

impl Runtime {
    async fn new(config: Config) -> Result<Self, Error> {
        let pool = PgPoolOptions::new()
            .connect(&format!(
                "postgres://{}:{}@{}:{}/{}",
                config.pg_opts.user,
                config.pg_opts.password,
                config.pg_opts.domain,
                config.pg_opts.port,
                config.pg_opts.database
            ))
            .await
            .expect("Cannot connect to database!");

        sqlx::query("CREATE EXTENSION IF NOT EXISTS vector")
            .execute(&pool)
            .await
            .expect("Cannot create pgvector extension!");

        let has_vectors = sqlx::query("SELECT content FROM linuxmcpsearch LIMIT 1")
            .fetch_one(&pool)
            .await;
        let runtime = Runtime {
            embedder: pick_embedder(config.embedder)?,
            pool,
        };
        match has_vectors {
            Ok(_) => (),
            Err(_) => init_table(&runtime, fake::vec![String; 1000000])
                .await
                .expect("Can't initialize embeddings table!"),
        };
        Ok(runtime)
    }
}

#[derive(Clone)]
struct Service {
    runtime: Arc<Runtime>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct SearchParams {
    query: String,
}

#[tool_router(server_handler)]
impl Service {
    async fn new(runtime: Runtime) -> Self {
        Service {
            runtime: Arc::new(runtime),
        }
    }

    #[tool(description = "Search Linux Documentation with a free-text query")]
    async fn search(
        &self,
        Parameters(SearchParams { query }): Parameters<SearchParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let rows =
            match sqlx::QueryBuilder::new("SELECT content FROM linuxmcpsearch ORDER BY embedding")
                .push(self.runtime.embedder.ordering_op())
                .push_bind(self.runtime.embedder.embed(&query).await)
                .push(" LIMIT 5")
                .build()
                .persistent(true)
                .fetch_all(&self.runtime.pool)
                .await
            {
                Ok(rows) => rows,
                Err(e) => {
                    return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                        "Search failed, database query error: {e}"
                    ))]));
                }
            };
        let mut contents = Vec::with_capacity(rows.len());
        // println!(
        //     "{:#?}",
        //     rows.iter()
        //         .map(|r| r.get::<String, &str>("QUERY PLAN"))
        //         .collect::<Vec<String>>()
        // );
        for row in rows {
            match row.try_get::<String, &str>("content") {
                Ok(content) => contents.push(ContentBlock::text(content)),
                Err(e) => {
                    return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                        "Search failed, malformed row: {e}"
                    ))]));
                }
            }
        }
        Ok(CallToolResult::success(contents))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = fake_config();
    let runtime = Runtime::new(config).await?;
    let service = Service::new(runtime).await;
    let running = service.serve((stdin(), stdout())).await?;
    running.waiting().await?;
    Ok(())
}

async fn init_table<I: IntoIterator<Item = String>>(
    runtime: &Runtime,
    docs: I,
) -> Result<(), sqlx::Error> {
    let start = Instant::now();
    sqlx::query("CREATE TABLE IF NOT EXISTS linuxmcpsearch (content text, embedding vector(1024))")
        .execute(&runtime.pool)
        .await
        .expect("Can't create table!");

    for text in docs.into_iter() {
        sqlx::query("INSERT INTO linuxmcpsearch ( content, embedding ) VALUES ( $1, $2 )")
            .bind(&text)
            .bind(runtime.embedder.embed(&text).await)
            .execute(&runtime.pool)
            .await
            .expect("Can't insert value!");
    }

    sqlx::QueryBuilder::new("CREATE INDEX ON linuxmcpsearch USING hnsw (embedding ")
        .push(runtime.embedder.vector_op() + ")")
        .build()
        .execute(&runtime.pool)
        .await
        .expect("Can't build index!");
    println!("time to build table: {} ms", start.elapsed().as_millis());
    Ok(())
}
