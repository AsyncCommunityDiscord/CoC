FROM lukemathwalker/cargo-chef:latest-rust-1.93-alpine3.22 AS chef
WORKDIR /app

FROM chef AS planner

COPY Cargo.toml .
COPY src ./src

RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

RUN cargo chef cook --release --recipe-path recipe.json

COPY Cargo.toml .
COPY static /app/static
COPY src ./src

RUN cargo build --release

###################################################

FROM alpine:latest AS runtime

WORKDIR /app

COPY --from=builder /app/static ./static
COPY --from=builder /app/target/release/coc-discord-bot .

CMD ["./coc-discord-bot"]
