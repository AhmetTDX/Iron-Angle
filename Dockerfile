FROM rust:latest AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY crates/game-core ./crates/game-core
COPY crates/game-server ./crates/game-server
COPY crates/game-client/Cargo.toml ./crates/game-client/Cargo.toml
RUN mkdir -p crates/game-client/src && echo "fn main() {}" > crates/game-client/src/main.rs

RUN cargo build --release -p game-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/iron-angle-server /usr/local/bin/iron-angle-server

ENV PORT=7777
EXPOSE 7777/tcp
EXPOSE 7777/udp

CMD ["iron-angle-server"]
