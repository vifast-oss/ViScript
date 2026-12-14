# SPDX-License-Identifier: MIT OR Apache-2.0
# Image máy chủ web ViScript (web/server/main.vis): tự cài Rust 1.100.1 (ghim
# như rust-toolchain.toml của repo), biên dịch `vis`, chạy server bằng uid 10001.
FROM debian:bookworm-slim

RUN apt-get update \
 && apt-get install -y --no-install-recommends curl ca-certificates build-essential pkg-config libsqlite3-dev \
 && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --default-toolchain 1.100.1 --profile minimal
ENV PATH="/root/.cargo/bin:${PATH}"

WORKDIR /src
COPY . /src
RUN cargo build --release -p vis-cli

RUN useradd -u 10001 -m visweb && mkdir -p /app/data && chown -R visweb:visweb /app
USER visweb
WORKDIR /app
ENV BIND_HOST=0.0.0.0 \
    PORT=8090 \
    STATIC_DIR=/src/web/dist \
    DATA_DIR=/app/data
EXPOSE 8090

CMD ["/src/target/release/vis", "run", "--no-strict-caps", "/src/web/server/main.vis"]
