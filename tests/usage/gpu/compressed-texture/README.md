# std.gpu.compressed_texture

`gpu.compressed_texture(file) -> Texture ! GpuError` makes a texture of the compressed blocks in a KTX2 file's bytes (BC1 to BC7, or ASTC 4×4), given to the GPU as they are. A file that isn't such a KTX2 file is `BadTexture`; a GPU that can't read its blocks is `Unavailable`. It needs `Window`. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-is-not-ktx2](basic-text-is-not-ktx2.kav) | basic | positive | text bytes are `BadTexture`; plain pixels instead. A case with a real KTX2 file waits until a case can carry a binary file |
| [forms-with-edges](forms-with-edges.kav) | forms | positive | with edges |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-bytes-joined](inputs-bytes-joined.kav) | inputs | positive | bytes joined |
| [types-each-error-matched](types-each-error-matched.kav) | types | positive | each error matched |
| n/a | nest | | a valid KTX2 file can't be written in a case without a file from outside, and the only answer to bytes that aren't one is `BadTexture` (basic, edges); `sample` on the CPU, its contract failure, needs a valid one too |
| n/a | chain | | a valid KTX2 file can't be written in a case without a file from outside, and the only answer to bytes that aren't one is `BadTexture` (basic, edges); `sample` on the CPU, its contract failure, needs a valid one too |
| n/a | places | | a valid KTX2 file can't be written in a case without a file from outside, and the only answer to bytes that aren't one is `BadTexture` (basic, edges); `sample` on the CPU, its contract failure, needs a valid one too |
| n/a | mix | | a valid KTX2 file can't be written in a case without a file from outside, and the only answer to bytes that aren't one is `BadTexture` (basic, edges); `sample` on the CPU, its contract failure, needs a valid one too |
| [edges-no-bytes](edges-no-bytes.kav) | edges | positive | no bytes |
| [misuse-a-file-name](misuse-a-file-name.kav) | misuse | negative | a file name |
| n/a | fails | | a valid KTX2 file can't be written in a case without a file from outside, and the only answer to bytes that aren't one is `BadTexture` (basic, edges); `sample` on the CPU, its contract failure, needs a valid one too |
| n/a | recipes | | a valid KTX2 file can't be written in a case without a file from outside, and the only answer to bytes that aren't one is `BadTexture` (basic, edges); `sample` on the CPU, its contract failure, needs a valid one too |
| n/a | stages | | the bytes are read while running: `check` refuses only a wrong argument type (misuse) |
