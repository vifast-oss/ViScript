# SPDX-License-Identifier: MIT OR Apache-2.0
# Image production cho viscript.vifast.org: chạy TRỰC TIẾP máy chủ ViScript
# (web/server/main.vis), không còn nginx. Traefik của Coolify lo TLS/HTTP/2.
#
# Build context do vis-web-deploy.sh chuẩn bị:
#   vis       - binary release đã build từ repo này
#   server/   - web/server (main.vis + lib/*.vis + i18n/*.json; static/ đã có trong dist/)
#   dist/     - web/dist đã qua vis-web-build
#   docs/     - Markdown nguồn guide (docs/<lang>/guide/*.md), render động lúc chạy
#
# Base Ubuntu 24.04 khớp glibc 2.39 của binary build trên host Ubuntu 26.04;
# Debian bookworm chỉ có glibc 2.36 nên không chạy được binary này.
FROM ubuntu:24.04

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates wget \
 && rm -rf /var/lib/apt/lists/*

RUN useradd -u 10001 -m visweb \
 && mkdir -p /app/web/server /app/web/dist /app/docs /app/data \
 && chown -R visweb:visweb /app

COPY vis /usr/local/bin/vis
COPY server/ /app/web/server/
COPY dist/ /app/web/dist/
COPY docs/ /app/docs/
RUN chmod 0755 /usr/local/bin/vis \
 && chown -R visweb:visweb /app/web /app/data

USER visweb
WORKDIR /app
# VD-867: http.serve được bind 0.0.0.0 (LAN/container), không cần relay TCP.
ENV BIND_HOST=0.0.0.0 \
    PORT=8080 \
    STATIC_DIR=/app/web/dist \
    DOCS_DIR=/app/docs \
    DATA_DIR=/app/data

EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD wget -qO- http://127.0.0.1:8080/healthz >/dev/null || exit 1

CMD ["/usr/local/bin/vis", "run", "--no-strict-caps", "--unlimited-budget", "/app/web/server/main.vis"]
