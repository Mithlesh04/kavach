# 2. Types: `Bytes`

Conformance tests for spec section [2.13 Bytes](../../../docs/spec/02-types/13-bytes.md): raw data, read and written as numbers. Part of the [02-types](README.md) list; format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.13, 14.19 | [fixed-bytes-index-past-the-end-is-an-error.kav](fixed-bytes-index-past-the-end-is-an-error.kav) | `crypto.sha256` gives a `Bytes<len: 32>`; an index written as a number past it is a compile error. | compile error |
| 2.13 | [fixed-bytes-fit-where-bytes-are-expected.kav](fixed-bytes-fit-where-bytes-are-expected.kav) | A `Bytes<len: n>` may go where `Bytes` is expected; plain `Bytes` become fixed only through `try` or `catch`. | runs |
| 2.13 | [bytes-of-a-list-literal-have-its-length.kav](bytes-of-a-list-literal-have-its-length.kav) | `Bytes([…])` of a list literal of `n` numbers is a `Bytes<len: n>`. | compile error |
| 2.13 | [bytes-hold-raw-data.kav](bytes-hold-raw-data.kav) | `Bytes` holds raw data: from text or `[UInt8]`, indexed, sliced, joined, compared, back to text. | runs |
| 2.13 | [bytes-index-out-of-range-panics.kav](bytes-index-out-of-range-panics.kav) | `b[i]` out of range panics. | panic |
| 2.13 | [bytes-crc32c-checksums.kav](bytes-crc32c-checksums.kav) | `b.crc32c()` matches the published CRC32C check vectors. | runs |
| 2.13 | [bytes-xxhash64-hashes.kav](bytes-xxhash64-hashes.kav) | `b.xxhash64()` is the XXH64 hash (seed 0), a `UInt64`, matching the reference implementation. | runs |
| 2.13 | [bytes-read-as-numbers.kav](bytes-read-as-numbers.kav) | `b.as_list<T>()` reads little-endian numbers, or gives `none` for a length that isn't a whole number of them. | runs |
| 2.13 | [as-list-needs-a-fixed-size-number.kav](as-list-needs-a-fixed-size-number.kav) | `b.as_list<T>()` takes only a number of fixed size. | compile error |
| 2.13 | [bytes-know-when-empty.kav](bytes-know-when-empty.kav) | `b.is_empty()` gives whether `Bytes` holds no bytes. | runs |
| 2.13, 6.1 | [each-length-of-bytes-is-its-own.kav](each-length-of-bytes-is-its-own.kav) | `len()` gives the length of the `Bytes` it is called on, also when they end with the same expression. | runs |
| 2.13 | [bytes-made-in-a-loop-are-read-there.kav](bytes-made-in-a-loop-are-read-there.kav) | `Bytes` made anew in each round of a loop and handed to a function are read there, by `len()` and by index, as any `Bytes` are. | runs |
| 2.13 | [bytes-index-of-finds-a-part.kav](bytes-index-of-finds-a-part.kav) | `b.index_of(part)` gives where `part` first appears in `b`, or `none`; an empty `part` is at 0. | runs |
| 2.13 | [bytes-read-numbers-at-a-place.kav](bytes-read-numbers-at-a-place.kav) | `b.read<T>(at, big_endian: false)` reads the number whose bytes start at `at`, in either order, or gives `none` when they don't all fit. | runs |
| 2.13 | [bytes-of-gives-a-numbers-bytes.kav](bytes-of-gives-a-numbers-bytes.kav) | `Bytes.of<T>(n, big_endian: false)` gives a number's bytes, in either order. | runs |
| 2.13 | [bytes-of-list-gives-a-lists-bytes.kav](bytes-of-list-gives-a-lists-bytes.kav) | `Bytes.of_list<T>(xs, big_endian: false)` gives the bytes of every number in a list, in order, each as `Bytes.of` gives it; `as_list` reads them back. | runs |
| 2.13 | [read-needs-a-fixed-size-number.kav](read-needs-a-fixed-size-number.kav) | `b.read<T>(at)`, `b.write<T>(at, n)` and `Bytes.of<T>(n)` take only a number of fixed size. | compile error |
| 2.13 | [bytes-write-numbers-in-place.kav](bytes-write-numbers-in-place.kav) | `b.write<T>(at, n, big_endian: false)` writes a number's bytes over a `let`'s from `at` on, in either order; another variable holding the same bytes keeps them. | runs |
| 2.13 | [bytes-write-out-of-range-panics.kav](bytes-write-out-of-range-panics.kav) | `b.write<T>(at, n)` panics when the bytes don't all fit: a write never makes `b` longer. | panic |
| 2.13 | [bytes-write-needs-a-let.kav](bytes-write-needs-a-let.kav) | `b.write<T>(at, n)` changes `b` in place, so `b` must be a `let`. | compile error |
| 2.13 | [bytes-read-varints.kav](bytes-read-varints.kav) | `b.read_varint(at)` reads an unsigned LEB128 number and where the bytes after it start, or gives `none` past the end, outside the bytes or past 64 bits. | runs |
| 2.13, 2.1 | [a-byte-is-a-uint8.kav](a-byte-is-a-uint8.kav) | `b[i]` is a `UInt8`, so using it as an `Int` needs a conversion. | compile error |
| 2.13, 2.1 | [bytes-are-made-from-uint8-values.kav](bytes-are-made-from-uint8-values.kav) | `Bytes(list)` takes a `[UInt8]`, so a literal item outside 0 to 255 is a compile error. | compile error |
| 2.13 | [bytes-get-and-slice-at-the-edges.kav](bytes-get-and-slice-at-the-edges.kav) | `b.get(i)` gives `none` outside the bytes, a negative `i` too; a slice `b[start:end]` clamps positions past the end; empty `Bytes` print as `Bytes()`. | runs |
| 2.13 | [bytes-join-only-with-bytes.kav](bytes-join-only-with-bytes.kav) | `a + b` joins two `Bytes`; text must be turned into bytes first. | compile error |
| 2.13 | [bytes-text-of-a-range.kav](bytes-text-of-a-range.kav) | `b.text(start, end)` is the bytes `start..end` as UTF-8 text, positions clamped as a slice clamps them, or `none` when they aren't valid UTF-8; `b[start:end].text()` gives the same. | runs |
| 2.13, 2.1 | [bytes-need-a-list-of-uint8.kav](bytes-need-a-list-of-uint8.kav) | `Bytes(list)` takes a `[UInt8]`; a `[Int]` must be converted item by item. | compile error |
| 2.13 | [bytes-read-signed-varints.kav](bytes-read-signed-varints.kav) | `b.read_svarint(at)` reads a signed LEB128 number and where the bytes after it start, or gives `none` past the end, outside the bytes or past `Int`. | runs |
| 2.13 | [bytes-push-varints.kav](bytes-push-varints.kav) | `b.push_varint(n)` adds a `UInt64` in unsigned LEB128 to the end of a `let`'s bytes, in as few bytes as it needs; `read_varint` reads it back. | runs |
| 2.13 | [bytes-push-signed-varints.kav](bytes-push-signed-varints.kav) | `b.push_svarint(n)` adds an `Int` in signed LEB128 to the end of a `let`'s bytes, in as few bytes as it needs; `read_svarint` reads it back. | runs |
| 2.13 | [bytes-push-varint-needs-a-let.kav](bytes-push-varint-needs-a-let.kav) | `b.push_varint(n)` and `b.push_svarint(n)` change `b` in place, so `b` must be a `let`. | compile error |
| 2.13, 6.1 | [each-length-of-bytes-is-its-own.kav](each-length-of-bytes-is-its-own.kav) | `len()` gives the length of the `Bytes` it is called on, also when they end with the same expression. | runs |
| 2.13 | [the-printed-form-of-bytes-warns.kav](the-printed-form-of-bytes-warns.kav) | `String(b)` of `Bytes` is their printed form, not their text, so it is a warning; `b.text()` gives the text. | warning |
