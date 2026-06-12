# Rust Extension Wasmtime 扩展示例

这个仓库是一个基于 Wasmtime Component Model 的最小 Rust 扩展系统示例。

宿主服务负责完整的分发链路：

1. 业务调用方发起 extension point 调用，例如 `barcode.lookup`。
2. `ExtensionBus` 询问 `CapabilityRegistry` 哪个扩展挂载在该 extension point 上。
3. `WasmRuntime` 创建新的 `Store<HostState>`，链接 Host API，实例化 component，
   并调用扩展导出的 `invoke` 函数。
4. 宿主根据 extension point schema 校验请求和响应 JSON，然后把类型化的 Rust 数据返回给调用方。

wasm 边界刻意保持通用：

```wit
export invoke: func(request: list<u8>) -> result<list<u8>, string>;
```

请求字节里放的是 `crates/extension-api` 定义的 JSON envelope，里面包含 `api_version`、
`point` 和 `payload`。这样既能保持扩展动态加载，也能让宿主继续按 API/WIT 版本和
extension point 做类型化校验。

`extension-api` 是宿主和扩展共同遵守的能力契约：它定义标准 request/response DTO、
`ExtensionApiVersion`、`ExtensionPoint` 枚举和 JSON schema。扩展 manifest 声明自己依赖的
API/WIT 版本，以及挂载到哪个 point，不定义 schema；不同客户或供应商的 HTTP/gRPC 字段差异
由扩展内部适配，最后统一转换成宿主需要的标准 response。

WIT 文件按契约版本放置，例如当前宿主使用的是 `wit/v0.0.1/extension.wit`。宿主自身可以是
`1.5.2` 之类的产品版本，但只要它加载的是 `0.0.1` 的扩展 API/WIT，扩展包就必须声明同一个
`api_version`。

扩展包 v1 使用 `.zip`。包内固定包含：

```text
extension.toml
extension.wasm
```

`extension.toml` 不写 wasm 路径；宿主安装 zip 时会读取这两个固定文件，校验 manifest、
extension point 和包结构，然后把 wasm 写入宿主自己的安装目录。

manifest 示例：

```toml
id = "barcode.openfoodfacts"
api_version = "0.0.1"

[[capabilities]]
point = "barcode.lookup"
```

## 目录结构

- `wit/v0.0.1/` 定义当前扩展 API/WIT 版本的 component ABI 和 Host API 接口。
- `crates/extension-api/` 放共享的 JSON envelope、`ExtensionPoint` 枚举、标准 DTO 和 schema。
- `crates/host/` 实现 `ExtensionBus`、`CapabilityRegistry`、`WasmRuntime` 和 manifest 加载。
- `extensions/barcode-openfoodfacts/` 是示例 Rust wasm component，实现了 `barcode.lookup`。

## 构建和测试

首次使用前安装 WASI Preview 2 target：

```bash
rustup target add wasm32-wasip2
```

运行完整测试：

```bash
cargo test
```

单独构建示例扩展：

```bash
cargo build -p barcode-openfoodfacts --target wasm32-wasip2
```

构建并打包成 zip：

```bash
cargo xtask build --release
```

这个命令由 workspace 里的 `xtask` crate 提供，会先执行 release wasm 构建，再把
`extensions/barcode-openfoodfacts/extension.toml` 和生成的 wasm 打包成
`target/barcode-openfoodfacts.zip`。没有放在 `build.rs` 里，是因为 Cargo 的 `build.rs`
在 crate 编译前运行，不适合作为“编译后把当前 wasm 打包”的 hook。

也可以显式指定扩展：

```bash
cargo xtask build --package barcode-openfoodfacts --manifest extensions/barcode-openfoodfacts/extension.toml --release
```

运行宿主示例：

```bash
cargo run -p jixiangup-host --example invoke
```

这个示例会先构建 wasm，再生成 `target/barcode-openfoodfacts.zip`，通过宿主安装器安装到
`target/installed-extensions/` 后再执行 extension point 调用。
