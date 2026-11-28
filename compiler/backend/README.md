# compiler/backend/

Code generators: KIR → machine code ([decision 0005](../../docs/decisions/0005-backends-cranelift-llvm-wasm.md)).

| Folder | Backend | Status |
|---|---|---|
| [cranelift/](cranelift/README.md) | Cranelift: fast compiles for development | Runs programs in memory (`kavach run --native`), and builds executables when LLVM can't |
| [llvm/](llvm/README.md) | LLVM: optimized release builds ([decision 0018](../../docs/decisions/0018-llvm-backend-through-llvm-tools.md)) | `kavach build` uses it when LLVM's tools are installed; every conformance test builds with it |
| [wgsl/](wgsl/README.md) | WGSL: the kernels of `gpu fn`s, run on the GPU through `wgpu` ([decision 0044](../../docs/decisions/0044-gpu-through-wgpu.md)) | Kernels for `map`, `filter`, `sum`, `min` and `max`, and the shaders of `gpu.pipeline` (spec 15.2, 15.3) |
