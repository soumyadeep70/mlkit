# MLKIT

## Building
Native (Linux / macOS / Windows)
```bash
cargo build --release --features viz --bin mlkit-viz
```
Web (WebAssembly)
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --release
```