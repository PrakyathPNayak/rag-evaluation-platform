FROM rust:1.88-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY server/Cargo.toml ./server/
COPY server/src/ ./server/src/
RUN cargo build --release --package rageval-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/rageval-server /usr/local/bin/rageval-server
EXPOSE 8080
CMD ["rageval-server"]
