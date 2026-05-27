use axum::{
    Router,
    http::{HeaderValue, Method, header},
    routing::{delete, get, patch, post},
};
use tokio::net::TcpListener;

use backend::*;
use state::AppState;
use tower_http::cors::CorsLayer;
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let pg_pool = config::db::get_pg_pool().await?;
    sqlx::migrate!("./migrations")
        .run(&pg_pool)
        .await
        .expect("Could not apply migrations on the database");

    let jwt_secret = dotenvy::var("JWT_SECRET").expect("No secret provided");
    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::DELETE,
            Method::PUT,
            Method::PATCH,
        ])
        .allow_origin("http://127.0.0.1:1234".parse::<HeaderValue>().unwrap())
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    let state = AppState {
        pool: pg_pool,
        jwt_secret,
    };

    let auth_router = Router::new()
        .route("/request-code", post(handlers::verification_code::create))
        .route("/verify-code", post(handlers::verification_code::verify))
        .route("/refresh", post(handlers::verification_code::refresh));

    let user_router = Router::new()
        .route(
            "/{id}",
            get(handlers::users::find_by_id)
                .delete(handlers::users::delete_user)
                .patch(handlers::users::update_profile),
        )
        .route("/phone/{phone_number}", get(handlers::users::find_by_phone));

    let chat_router = Router::new()
        .route("/", post(handlers::chat::create))
        .route("/inbox", get(handlers::chat_member::fetch_user_inbox))
        .route(
            "/{chat_id}",
            patch(handlers::chat::update_group_name).get(handlers::chat::find_by_id),
        )
        .route(
            "/{chat_id}/read",
            post(handlers::message_receipt::mark_chat_as_read),
        )
        .route(
            "/{chat_id}/messages",
            get(handlers::message::fetch_for_chat),
        )
        .route(
            "/{chat_id}/members",
            post(handlers::chat_member::add).get(handlers::chat_member::fetch_participants),
        )
        .route(
            "/{chat_id}/members/me",
            delete(handlers::chat_member::exit_group),
        )
        .route(
            "/{chat_id}/members/{user_id}",
            delete(handlers::chat_member::remove_from_group),
        );

    let message_router = Router::new()
        .route("/", post(handlers::message::send))
        .route(
            "/{message_id}",
            patch(handlers::message::edit)
                .get(handlers::message::find_by_id)
                .delete(handlers::message::delete),
        )
        .route(
            "/{message_id}/receipts",
            get(handlers::message_receipt::fetch_for_message),
        )
        .route(
            "/{message_id}/delivered",
            post(handlers::message_receipt::mark_delivered),
        )
        .route(
            "/{message_id}/read",
            post(handlers::message_receipt::mark_read),
        );

    let contact_router = Router::new()
        .route(
            "/{user_id}",
            delete(handlers::contact::delete).get(handlers::contact::get_profile),
        )
        .route("/{user_id}/name", patch(handlers::contact::update_name))
        .route(
            "/",
            get(handlers::contact::fetch_all_contacts).post(handlers::contact::add),
        );

    let app = Router::new()
        .nest("/auth", auth_router)
        .nest("/users", user_router)
        .nest("/chats", chat_router)
        .nest("/messages", message_router)
        .nest("/contacts", contact_router)
        .layer(cors)
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:8080").await?;

    axum::serve(listener, app).await?;
    //fetch-for-chat,
    Ok(())
}
