# Build stage
FROM rust:1.89 AS builder

WORKDIR /app

COPY . .

RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/rustchef /usr/local/bin/rustchef

ENTRYPOINT ["rustchef"]