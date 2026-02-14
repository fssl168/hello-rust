# 冒泡排序可视化工具

这是一个使用Rust和egui框架开发的冒泡排序可视化工具，支持Windows和Linux平台。

## 功能特点

- 图形化界面展示冒泡排序过程
- 支持自定义输入数字序列
- 自动转换中文逗号为英文逗号
- 跨平台支持（Windows和Linux）
- 中文字体支持

## 快速开始

### Windows平台

1. 运行构建脚本：
   ```bash
   .\build-windows.bat
   ```

2. 运行生成的二进制文件：
   ```bash
   .\target\release\untitled1.exe
   ```

### Linux平台

#### 方法1：使用GitHub Actions（推荐）

1. 运行初始化脚本：
   ```bash
   .\init-git.bat
   ```

2. 按照脚本提示在GitHub上创建仓库并推送代码

3. 创建发布标签：
   ```bash
   git tag v1.0.0
   git push origin v1.0.0
   ```

4. 从GitHub发布页面下载 `untitled1-linux-amd64` 文件

#### 方法2：在Linux系统上直接构建

```bash
# 安装Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 克隆仓库并构建
git clone <your-repo-url>
cd untitled1
cargo build --release

# 运行
./target/release/untitled1
```

#### 方法3：使用WSL（Windows Subsystem for Linux）

1. 安装WSL和Ubuntu发行版：
   ```powershell
   # 在管理员PowerShell中运行
   wsl --install
   ```

2. 运行构建脚本：
   ```bash
   .\build-linux-wsl.bat
   ```

## 使用说明

1. 在输入框中输入数字，使用逗号分隔（支持中文逗号"，"和英文逗号","）
2. 点击"执行排序"按钮
3. 查看原始数组和排序后的结果

## 项目结构

```
untitled1/
├── src/
│   └── main.rs              # 主程序代码
├── .github/workflows/
│   └── build.yml            # GitHub Actions构建配置
├── build-windows.bat        # Windows构建脚本
├── build-linux-wsl.bat       # WSL Linux构建脚本
├── build-linux.bat          # Docker Linux构建脚本
├── build-linux.sh           # Linux/Mac Docker构建脚本
├── init-git.bat             # Git初始化脚本
├── Dockerfile               # Docker构建配置
├── Cargo.toml               # Rust项目配置
└── README.md                # 项目说明
```

## 依赖项

- eframe: GUI框架
- egui: GUI组件库
- Windows特定依赖（仅在Windows平台使用）:
  - windows
  - winapi

## 系统要求

### Windows
- Windows 10或更高版本
- 无需额外依赖

### Linux
- X11或Wayland窗口系统
- 以下库（Ubuntu/Debian）：
  ```bash
  sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
  ```

## 许可证

MIT License