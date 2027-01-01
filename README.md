# rgif —— 便携屏幕录制 GIF 工具（Rust 重写）

> **基于 [ScreenToGif](https://github.com/NickeManarin/ScreenToGif)（MS-PL 许可）的净室 Rust 重写**。
> 仅参考原项目的功能行为，未复用任何原代码；原项目使用 .NET（新版依赖 .NET 11 运行时），
> 本项目以纯 Rust 实现相同核心能力，目标是**单 exe、零运行时依赖、开箱即用**。

## 特性

- **开箱即用**：单个 exe，静态链接，无需 .NET / VC++ 运行库，拷到任何 Windows x64 机器直接运行
- **零第三方 crate**：Win32 采集与 GIF 编码均为手写实现（FFI 只调用系统 DLL），供应链面积极小
- 屏幕区域录制（全屏半透明覆盖窗拖拽选框，或 `--area x,y,w,h` 指定）
- 逐帧 GDI 采集（支持高 DPI，`SetProcessDPIAware`）
- GIF89a 编码：中位切分调色板量化 + LZW 压缩，每帧独立局部调色板
- 帧率自适应回放：按每帧实际采集耗时写入延迟，长录制不失速
- 录制中按 `ESC` 停止并自动保存

## 用法

```
rgif                        # 弹出选框，拖拽选择区域后自动开始录制
rgif --area 100,100,800,600 --fps 15 --out demo.gif
rgif --max 120              # 最长录制 120 秒
```

录制中按 `ESC` 停止并保存 GIF。

## 构建（wslc 容器内交叉编译）

```bash
# 容器内准备（一次性）
rustup target add x86_64-pc-windows-gnu
apt install mingw-w64

# 交叉编译
cargo build --release --target x86_64-pc-windows-gnu
# 产物: target/x86_64-pc-windows-gnu/release/rgif.exe（静态链接，免依赖）
```

## 许可证与合规（MS-PL）

原项目 ScreenToGif 采用 [Microsoft Public License (MS-PL)](LICENSE.txt)。依据其第 2(A) 条，
允许制作衍生作品并分发；本项目遵循以下义务：

1. **商标（第 3A 条）**：本项目不使用 "ScreenToGif" 名称、原作者署名或原 logo，程序名为 `rgif`；
2. **声明保留（第 3C 条）**：随源码分发原项目 `LICENSE.txt` 全文；
3. **源码分发（第 3D 条）**：本项目分发源码时附完整 MS-PL 文本（见 LICENSE.txt），与衍生作品一同发布。

本仓库中 `LICENSE.txt` 为原项目随源文件分发的 MS-PL 许可文本副本。