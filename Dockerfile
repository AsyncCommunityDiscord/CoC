FROM rust:alpine AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src && echo 'fn main() {}' >> src/main.rs
RUN cargo build || true

COPY src ./src

RUN cargo build

###################################################

FROM alpine:latest AS runtime

WORKDIR /app

COPY --from=builder /app/target/debug/coc-discord-bot .

CMD ["./coc-discord-bot"]
