# 冒泡排序可视化工具 - 项目总结

## 项目概述

这是一个使用Rust和egui框架开发的冒泡排序可视化工具，支持Windows和Linux平台。该工具提供了一个直观的图形界面，用户可以输入自定义数字序列，然后观察冒泡排序算法的执行过程。

## 主要功能

1. **图形化界面**：使用egui框架创建的现代化用户界面
2. **冒泡排序可视化**：实时展示排序过程
3. **自定义输入**：支持用户输入任意数字序列
4. **智能输入处理**：自动转换中文逗号为英文逗号
5. **跨平台支持**：同时支持Windows和Linux平台
6. **中文字体支持**：在不同平台上自动适配中文字体

## 技术实现

### 核心技术栈

- **编程语言**：Rust
- **GUI框架**：eframe和egui
- **排序算法**：冒泡排序
- **平台特定依赖**：
  - Windows：windows和winapi库
  - Linux：无额外依赖

### 关键实现细节

1. **字体适配**：
   - Windows：使用微软雅黑字体
   - Linux：尝试多种字体（DejaVuSans、LiberationSans、NotoSansCJK、文泉驿正黑）

2. **输入处理**：
   - 使用`replace('，', ",")`方法自动转换中文逗号
   - 使用`split(',')`方法解析数字序列

3. **条件编译**：
   - 使用`#[cfg(target_os = "windows")]`和`#[cfg(target_os = "linux")]`实现平台特定代码

## 构建和部署

### Windows平台

1. **本地构建**：
   ```bash
   .\build-windows.bat
   ```

2. **运行**：
   ```bash
   .\target\release\untitled1.exe
   ```

### Linux平台

提供了多种构建方法：

1. **GitHub Actions**（推荐）：
   - 自动构建和发布
   - 无需本地Linux环境

2. **WSL**：
   - 在Windows上使用Linux子系统
   - 运行`.\build-linux-wsl.bat`

3. **Linux直接构建**：
   - 在Linux系统上直接构建
   - 需要安装Rust和必要的依赖

4. **Docker**：
   - 使用Docker容器构建
   - 跨平台支持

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
├── README.md                # 项目说明
├── BUILD_LINUX.md           # Linux构建指南
└── PROJECT_SUMMARY.md       # 项目总结（本文件）
```

## 使用说明

1. 在输入框中输入数字，使用逗号分隔（支持中文逗号"，"和英文逗号","）
2. 点击"执行排序"按钮
3. 查看原始数组和排序后的结果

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

## 未来改进方向

1. **更多排序算法**：添加其他排序算法的可视化，如快速排序、归并排序等
2. **动画效果**：增强排序过程的动画效果，使算法执行更加直观
3. **性能统计**：添加排序时间和比较次数的统计
4. **主题支持**：添加深色/浅色主题切换
5. **国际化**：支持多语言界面

## 许可证

MIT License