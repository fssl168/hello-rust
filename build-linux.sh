#!/bin/bash

echo "正在构建Linux AMD64版本..."

# 检查Docker是否安装
if ! command -v docker &> /dev/null; then
    echo "错误: 未找到Docker，请先安装Docker"
    exit 1
fi

# 构建Docker镜像
echo "正在构建Docker镜像..."
docker build -t untitled1-linux .

# 创建容器并复制二进制文件
echo "正在提取二进制文件..."
docker create --name temp-container untitled1-linux
docker cp temp-container:/usr/local/bin/untitled1 ./untitled1-linux-amd64
docker rm temp-container

echo "构建完成！二进制文件已保存为 untitled1-linux-amd64"