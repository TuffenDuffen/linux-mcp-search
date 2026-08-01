FROM debian:trixie

# WORKDIR /usr/src/linuxmcpsearch
# COPY . .

# RUN cargo install --path .

COPY target/release/linux-mcp-search /usr/bin
CMD ["linux-mcp-search"]
