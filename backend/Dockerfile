FROM rust:latest

WORKDIR /app

ENV SQLX_OFFLINE=true

RUN cargo install cargo-watch

COPY . .

EXPOSE 8080

CMD ["cargo", "watch", "-x", "run"]