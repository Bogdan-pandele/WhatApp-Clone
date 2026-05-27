use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn get_pg_pool() -> Result<PgPool, sqlx::Error> {
    let connect_options = sqlx::postgres::PgConnectOptions::new()
        .host("db")
        .port(5432)
        .database(&std::env::var("POSTGRES_DB").expect("No schema defined in .env"))
        .username(&std::env::var("POSTGRES_USER").expect("No user defined in .env"))
        .password(&std::env::var("POSTGRES_PASSWORD").expect("No password defined in .env"));

    PgPoolOptions::new()
        .max_connections(15)
        .connect_with(connect_options)
        .await
}
