# 使用官方Rust镜像作为基础镜像
FROM rust:1.70 as builder

# 设置工作目录
WORKDIR /app

# 复制Cargo.toml和Cargo.lock
COPY Cargo.toml Cargo.lock ./

# 创建一个空的src/main.rs来预构建依赖
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# 复制源代码
COPY src ./src

# 构建应用
RUN cargo build --release

# 运行时镜像
FROM debian:bullseye-slim

# 安装必要的运行时库
RUN apt-get update && apt-get install -y \
    libxkbcommon-dev \
    libwayland-dev \
    libx11-dev \
    libgl1-mesa-dev \
    && rm -rf /var/lib/apt/lists/*

# 复制构建的二进制文件
COPY --from=builder /app/target/release/untitled1 /usr/local/bin/

# 设置工作目录
WORKDIR /root

# 运行应用
CMD ["untitled1"]