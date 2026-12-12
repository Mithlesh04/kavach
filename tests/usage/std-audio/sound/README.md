# std.audio.sound

`audio.sound(samples, rate, channels) -> Sound` makes a sound of `samples`, a `[Float32]` each from -1 to 1, at `rate` frames a second (1,000 to 384,000), with 1 or 2 `channels`; with two, left and right take turns. `sound.rate`, `sound.channels`, `sound.frames` and `sound.seconds()` describe it. Making a sound needs nothing: it is data until it plays. Spec [14.27](../../../../docs/spec/14-standard-library/27-audio.md).

`std.audio` is experimental (spec 12.8): its items get `basic` cases only until it is stable; its `misuse` case was written before that rule.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-frames-and-seconds](basic-frames-and-seconds.kav) | basic | positive | 8 samples in 2 channels at 1,000 frames a second |
| [misuse-samples-are-float32](misuse-samples-are-float32.kav) | misuse | negative | a `[Float]` of samples |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
